// SDL owns the OS handles and event queue. Keep FFI on the main thread.
use crate::{
    content::*,
    game::*,
    ids::*,
    ui::{Screen, Screen::*, Ui},
    world::*,
};
use anyhow::{Context, Result, ensure};
use raw_window_handle::*;
use sdl3_sys::everything::*;
use std::{
    ffi::CStr,
    ptr::{NonNull, null_mut},
};
type Key = SDL_Scancode;
type Button = SDL_GamepadButton;
type Axis = SDL_GamepadAxis;

pub struct Window(*mut SDL_Window);
fn error() -> String {
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
impl Window {
    pub fn new(headless: bool) -> Result<Self> {
        unsafe {
            if headless {
                SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1".as_ptr());
            }
            ensure!(SDL_Init(SDL_INIT_VIDEO), "SDL video: {}", error());
            SDL_InitSubSystem(SDL_INIT_GAMEPAD);
            SDL_InitSubSystem(SDL_INIT_AUDIO);
            if headless {
                return Ok(Self(null_mut()));
            }
            let w = SDL_CreateWindow(
                c"Ochre Reach".as_ptr(),
                1280,
                800,
                SDL_WINDOW_VULKAN | SDL_WINDOW_RESIZABLE,
            );
            ensure!(!w.is_null(), "Cannot create window: {}", error());
            SDL_SetWindowMinimumSize(w, 800, 540);
            Ok(Self(w))
        }
    }
    pub fn size(&self) -> (u32, u32) {
        let (mut w, mut h) = (1280, 800);
        if !self.0.is_null() {
            unsafe {
                SDL_GetWindowSizeInPixels(self.0, &mut w, &mut h);
            }
        }
        (w.max(1) as u32, h.max(1) as u32)
    }
    pub fn surface<'a>(&'a self, i: &wgpu::Instance) -> Result<wgpu::Surface<'a>> {
        // The returned surface borrows this SDL window, including its display.
        unsafe {
            let props = SDL_GetWindowProperties(self.0);
            let get = |k| NonNull::new(SDL_GetPointerProperty(props, k, null_mut()));
            let (display, window) =
                if let Some(surface) = get(SDL_PROP_WINDOW_WAYLAND_SURFACE_POINTER) {
                    let display = get(SDL_PROP_WINDOW_WAYLAND_DISPLAY_POINTER)
                        .context("Missing Wayland display")?;
                    (
                        RawDisplayHandle::Wayland(WaylandDisplayHandle::new(display)),
                        RawWindowHandle::Wayland(WaylandWindowHandle::new(surface)),
                    )
                } else {
                    let display = get(SDL_PROP_WINDOW_X11_DISPLAY_POINTER)
                        .context("Expected Wayland or X11")?;
                    let id = SDL_GetNumberProperty(props, SDL_PROP_WINDOW_X11_WINDOW_NUMBER, 0);
                    ensure!(id != 0, "Missing X11 window");
                    (
                        RawDisplayHandle::Xlib(XlibDisplayHandle::new(Some(display), 0)),
                        RawWindowHandle::Xlib(XlibWindowHandle::new(id as u64)),
                    )
                };
            Ok(
                i.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                    raw_display_handle: Some(display),
                    raw_window_handle: window,
                })?,
            )
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                SDL_DestroyWindow(self.0)
            }
            SDL_Quit()
        }
    }
}
pub struct Controls<'a> {
    window: &'a Window,
    pad: *mut SDL_Gamepad,
    audio: *mut SDL_AudioStream,
    pub running: bool,
    pub started: bool,
    pub save: bool,
    primary: bool,
    primary_consumed: bool,
    secondary: bool,
    repeat: bool,
    last_use: bool,
    cooldown: f32,
    armed: bool,
    sprint: bool,
}
impl Drop for Controls<'_> {
    fn drop(&mut self) {
        self.disconnect();
        if !self.audio.is_null() {
            unsafe { SDL_DestroyAudioStream(self.audio) }
        }
    }
}
impl<'a> Controls<'a> {
    pub fn new(window: &'a Window, ui: &mut Ui) -> Self {
        let mut c = Self {
            window,
            pad: null_mut(),
            audio: null_mut(),
            running: true,
            started: false,
            save: false,
            primary: false,
            primary_consumed: false,
            secondary: false,
            repeat: false,
            last_use: false,
            cooldown: 0.,
            armed: false,
            sprint: false,
        };
        unsafe {
            let spec = SDL_AudioSpec {
                format: SDL_AUDIO_F32,
                channels: 1,
                freq: 24000,
            };
            c.audio = SDL_OpenAudioDeviceStream(
                SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK,
                &spec,
                None,
                null_mut(),
            );
            if !c.audio.is_null() {
                SDL_ResumeAudioStreamDevice(c.audio);
            }
            let mut count = 0;
            let ids = SDL_GetGamepads(&mut count);
            if !ids.is_null() {
                for i in 0..count {
                    c.connect(*ids.add(i as usize));
                }
                SDL_free(ids.cast());
            }
        }
        ui.pad = !c.pad.is_null();
        c
    }
    fn connect(&mut self, id: SDL_JoystickID) {
        if self.pad.is_null() {
            self.pad = unsafe { SDL_OpenGamepad(id) };
        }
    }
    fn matches(&self, id: SDL_JoystickID) -> bool {
        !self.pad.is_null() && unsafe { SDL_GetGamepadID(self.pad) == id }
    }
    fn disconnect(&mut self) {
        if !self.pad.is_null() {
            unsafe { SDL_CloseGamepad(self.pad) }
            self.pad = null_mut();
            self.sprint = false
        }
    }
    fn down(&self, b: Button) -> bool {
        !self.pad.is_null() && unsafe { SDL_GetGamepadButton(self.pad, b) }
    }
    fn axis(&self, a: Axis) -> f32 {
        if self.pad.is_null() {
            0.
        } else {
            unsafe { SDL_GetGamepadAxis(self.pad, a) as f32 / 32768. }
        }
    }
    fn stick(&self, x: Axis, y: Axis) -> V {
        let v = v3(self.axis(x), self.axis(y), 0.);
        v.normalize_or_zero() * ((v.length() - 0.17) / 0.83).clamp(0., 1.)
    }
    pub fn sound(&self, g: &mut Game) {
        for kind in g.sounds.drain(..) {
            if self.audio.is_null() || unsafe { SDL_GetAudioStreamQueued(self.audio) } > 24000 {
                continue;
            }
            let n = match kind {
                3 => 13200,
                0 => 1800,
                _ => 3000,
            };
            let mut noise = 0.;
            let mut samples = Vec::with_capacity(n);
            for i in 0..n {
                let t = i as f32 / 24000.;
                noise = noise * 0.74 + 0.26 * (rnd(i as i32, n as i32, 0) - 0.5);
                let f = match kind {
                    0 => 78.,
                    1 => 150.,
                    4 => 52.,
                    5 => 387.,
                    _ => 226.,
                };
                let mut v = ((t * f * std::f32::consts::TAU * (1. - t * 3.)).sin() * 0.32
                    + noise * 3.)
                    * (-t * 35.).exp()
                    * if kind == 0 { 0.13 } else { 0.44 };
                if kind == 3 {
                    v = 0.;
                    for (j, hz) in [523., 659., 784.].into_iter().enumerate() {
                        let x = t - 0.08 * j as f32;
                        if x > 0. {
                            v += 0.16 * (std::f32::consts::TAU * x * hz).sin() * (-10. * x).exp()
                        }
                    }
                }
                samples.push(v * ((n - i) as f32 * 0.01).min(1.));
            }
            unsafe {
                SDL_PutAudioStreamData(self.audio, samples.as_ptr().cast(), (n * 4) as i32);
            }
        }
    }
    fn show(&mut self, g: &mut Game, u: &mut Ui, s: Screen) {
        if s == Play {
            self.started = true
        }
        if s == Pause {
            self.save = true
        }
        if s == Pack {
            u.reset_pack(g);
            g.ttl = 0.;
        }
        if matches!(s, Wardrobe | Workshop | Fieldwork) {
            u.focus = 0;
            g.ttl = 0.;
        }
        u.screen = s;
        self.primary = false;
        self.primary_consumed = false;
        self.secondary = false;
        self.armed = false;
        self.last_use = false;
        self.repeat = false;
        g.progress = 0.;
        if !self.window.0.is_null() {
            unsafe {
                SDL_SetWindowRelativeMouseMode(self.window.0, s == Play);
            }
        }
    }
    fn key(&mut self, g: &mut Game, u: &mut Ui, k: Key) {
        if k == Key::F11 && !self.window.0.is_null() {
            unsafe {
                let w = self.window.0;
                SDL_SetWindowFullscreen(
                    w,
                    (SDL_GetWindowFlags(w).0 & SDL_WINDOW_FULLSCREEN.0) == 0,
                );
            }
            return;
        }
        if k == Key::F7 && matches!(u.screen, Title | Pause | Play) {
            g.toggle_shader();
            return;
        }
        if k == Key::F8 && matches!(u.screen, Title | Pause | Play) {
            g.toggle_step();
            return;
        }
        if k == Key::F4 && matches!(u.screen, Title | Pause | Play | Pack) {
            g.toggle_creative();
            u.reset_pack(g);
            return;
        }
        if matches!(u.screen, Title | Pause) {
            if k == Key::Q {
                self.running = false
            }
            if matches!(k, Key::RETURN | Key::SPACE | Key::ESCAPE) {
                self.show(g, u, Play)
            }
            return;
        }
        if u.screen == Fieldwork {
            match k {
                Key::ESCAPE | Key::B => self.show(g, u, Play),
                Key::LEFT | Key::RIGHT | Key::TAB => {
                    u.field_change(g, if k == Key::LEFT { -1 } else { 1 }, 0)
                }
                Key::UP | Key::DOWN => u.field_change(g, 0, if k == Key::UP { -1 } else { 1 }),
                Key::Q | Key::E => u.field_change(g, 0, if k == Key::Q { -9 } else { 9 }),
                Key::RETURN | Key::SPACE => g.field_action(u.field_tab, u.focus, k == Key::SPACE),
                _ => {}
            }
            return;
        }
        if matches!(u.screen, Wardrobe | Workshop) {
            match k {
                Key::ESCAPE => self.show(g, u, Play),
                Key::C if u.screen == Wardrobe => self.show(g, u, Play),
                Key::K if u.screen == Workshop => self.show(g, u, Play),
                Key::DOWN | Key::UP => {
                    u.navigate(g, if k == Key::UP { -1 } else { 1 }, 0, 0, false)
                }
                Key::LEFT | Key::RIGHT => {
                    u.navigate(g, 0, if k == Key::LEFT { -1 } else { 1 }, 0, false)
                }
                Key::Q | Key::E | Key::TAB => {
                    u.navigate(g, 0, 0, if k == Key::Q { -1 } else { 1 }, false)
                }
                Key::SPACE | Key::RETURN => u.navigate(g, 0, 0, 0, true),
                _ => {}
            }
            return;
        }
        if (Key::_1.0..=Key::_8.0).contains(&k.0) {
            g.slot = (k.0 - Key::_1.0) as usize;
            if u.screen == Pack {
                u.pack_number(g);
            }
            g.progress = 0.;
        }
        match k {
            Key::TAB if u.screen == Pack => u.cycle_pack(g, 1),
            Key::LEFT if u.screen == Pack => u.pack_nav(g, -1, 0),
            Key::RIGHT if u.screen == Pack => u.pack_nav(g, 1, 0),
            Key::UP if u.screen == Pack => u.pack_nav(g, 0, -1),
            Key::DOWN if u.screen == Pack => u.pack_nav(g, 0, 1),
            Key::RETURN | Key::SPACE if u.screen == Pack => {
                u.pack_action(g, u.focus, k == Key::SPACE, false)
            }
            Key::ESCAPE => self.show(g, u, if u.screen == Play { Pause } else { Play }),
            Key::B => self.show(g, u, Fieldwork),
            Key::C => self.show(g, u, Wardrobe),
            Key::K => self.show(g, u, Workshop),
            Key::V => {
                g.third = !g.third;
                self.show(g, u, Play)
            }
            Key::J => self.show(g, u, if u.screen == Journal { Play } else { Journal }),
            Key::E => self.show(g, u, if u.screen == Pack { Play } else { Pack }),
            _ if u.screen != Play => {}
            Key::H => g.home(),
            Key::F1 => u.hidden = !u.hidden,
            Key::G => u.section = !u.section,
            Key::F => {
                if g.score() == 10 || g.pack.creative {
                    g.flying = !g.flying;
                    g.note(if g.flying {
                        "Flight enabled"
                    } else {
                        "Flight off"
                    })
                } else {
                    g.note("Collect all 10 rock samples to fly")
                }
            }
            _ => {}
        }
    }
    fn button(&mut self, g: &mut Game, u: &mut Ui, b: Button) {
        u.pad = true;
        if matches!(u.screen, Title | Pause) {
            if b == Button::RIGHT_SHOULDER {
                g.toggle_shader();
                return;
            }
            if b == Button::NORTH {
                g.toggle_step();
                return;
            }
            if b == Button::WEST {
                g.toggle_creative();
                return;
            }
            if matches!(b, Button::SOUTH | Button::START) {
                self.show(g, u, Play)
            }
            if b == Button::EAST {
                self.running = false
            }
            return;
        }
        if u.screen == Fieldwork {
            match b {
                Button::EAST | Button::START => self.show(g, u, Play),
                Button::DPAD_UP | Button::DPAD_DOWN => {
                    u.field_change(g, 0, if b == Button::DPAD_UP { -1 } else { 1 })
                }
                Button::DPAD_LEFT | Button::DPAD_RIGHT => {
                    u.field_change(g, if b == Button::DPAD_LEFT { -1 } else { 1 }, 0)
                }
                Button::LEFT_SHOULDER | Button::RIGHT_SHOULDER => {
                    u.field_change(g, 0, if b == Button::LEFT_SHOULDER { -9 } else { 9 })
                }
                Button::SOUTH | Button::WEST => {
                    g.field_action(u.field_tab, u.focus, b == Button::WEST)
                }
                _ => {}
            }
            return;
        }
        if matches!(u.screen, Wardrobe | Workshop) {
            match b {
                Button::EAST | Button::START => self.show(g, u, Play),
                Button::DPAD_UP | Button::DPAD_DOWN => {
                    u.navigate(g, if b == Button::DPAD_UP { -1 } else { 1 }, 0, 0, false)
                }
                Button::DPAD_LEFT | Button::DPAD_RIGHT => {
                    u.navigate(g, 0, if b == Button::DPAD_LEFT { -1 } else { 1 }, 0, false)
                }
                Button::LEFT_SHOULDER | Button::RIGHT_SHOULDER => u.navigate(
                    g,
                    0,
                    0,
                    if b == Button::LEFT_SHOULDER { -1 } else { 1 },
                    false,
                ),
                Button::SOUTH => u.navigate(g, 0, 0, 0, true),
                Button::WEST if u.screen == Wardrobe => u.navigate(g, 0, 0, 0, true),
                _ => {}
            }
            return;
        }
        match b {
            Button::LEFT_SHOULDER | Button::RIGHT_SHOULDER if u.screen == Pack => {
                if g.pack.creative || u.craft {
                    u.cycle_pack(g, if b == Button::LEFT_SHOULDER { -1 } else { 1 })
                } else {
                    u.pack_action(
                        g,
                        u.focus,
                        b == Button::RIGHT_SHOULDER,
                        b == Button::LEFT_SHOULDER,
                    )
                }
            }
            Button::RIGHT_STICK if u.screen == Pack => self.show(g, u, Fieldwork),
            Button::NORTH if u.screen == Pack => self.show(g, u, Wardrobe),
            Button::BACK if u.screen == Pack => self.show(g, u, Workshop),
            Button::LEFT_STICK if u.screen == Pack => self.key(g, u, Key::V),
            Button::START => self.show(g, u, Pause),
            Button::BACK => self.key(g, u, Key::J),
            Button::LEFT_SHOULDER | Button::RIGHT_SHOULDER => {
                g.slot = (g.slot + if b == Button::LEFT_SHOULDER { 7 } else { 1 }) % 8;
                g.progress = 0.
            }
            Button::WEST => self.key(g, u, if u.screen == Pack { Key::TAB } else { Key::E }),
            Button::EAST if u.screen != Play => self.show(g, u, Play),
            _ if u.screen == Pack => match b {
                Button::DPAD_UP => u.pack_nav(g, 0, -1),
                Button::DPAD_DOWN => u.pack_nav(g, 0, 1),
                Button::DPAD_LEFT => u.pack_nav(g, -1, 0),
                Button::DPAD_RIGHT => u.pack_nav(g, 1, 0),
                Button::SOUTH => u.pack_action(g, u.focus, false, false),
                _ => {}
            },
            _ if u.screen != Play => {}
            Button::LEFT_STICK => self.sprint = !self.sprint,
            Button::RIGHT_STICK => {
                let h = g.aim();
                if h.id > 0 {
                    g.select(h.id)
                }
            }
            Button::DPAD_UP => self.key(g, u, Key::G),
            Button::DPAD_LEFT => self.key(g, u, Key::H),
            Button::DPAD_RIGHT => self.key(g, u, Key::F),
            Button::DPAD_DOWN => self.key(g, u, Key::F1),
            _ => {}
        }
    }
    fn use_item(&mut self, g: &mut Game, u: &mut Ui) {
        if let Some(i) = g.resident_target() {
            self.repeat = false;
            g.trade(i);
            return;
        }
        let h = g.aim();
        if matches!(h.id, HEARTH | FOUNDRY | STAKES | LAVA) && g.sheep_target().is_none() {
            u.tab = match h.id {
                HEARTH => 1,
                STAKES => 0,
                _ => 2,
            };
            self.show(g, u, Workshop);
            return;
        }
        self.repeat = (solid(g.held()) || g.held() == WATER) && !crop(h.id);
        self.cooldown = 0.21;
        g.interact(h)
    }
    pub fn pump(&mut self, g: &mut Game, u: &mut Ui) {
        let (mut w, mut h) = (1280, 800);
        // SDL_PollEvent initializes the union. Only access the member indicated by type.
        unsafe {
            if !self.window.0.is_null() {
                SDL_GetWindowSize(self.window.0, &mut w, &mut h);
            }
            let sx = u.w / w.max(1) as f32;
            let sy = u.h / h.max(1) as f32;
            let mut e: SDL_Event = std::mem::zeroed();
            while SDL_PollEvent(&mut e) {
                match SDL_EventType(e.r#type) {
                    SDL_EVENT_QUIT | SDL_EVENT_WINDOW_CLOSE_REQUESTED => self.running = false,
                    SDL_EVENT_WINDOW_FOCUS_LOST if u.screen == Play => self.show(g, u, Pause),
                    SDL_EVENT_GAMEPAD_ADDED => {
                        self.connect(e.gdevice.which);
                        u.pad = !self.pad.is_null();
                    }
                    SDL_EVENT_GAMEPAD_REMOVED if self.matches(e.gdevice.which) => {
                        self.disconnect();
                        u.pad = false;
                        if u.screen == Play {
                            self.show(g, u, Pause)
                        }
                    }
                    SDL_EVENT_GAMEPAD_BUTTON_DOWN if self.matches(e.gbutton.which) => {
                        self.button(g, u, SDL_GamepadButton(e.gbutton.button as i32))
                    }
                    SDL_EVENT_KEY_DOWN if !e.key.repeat => {
                        u.pad = false;
                        self.key(g, u, e.key.scancode)
                    }
                    SDL_EVENT_MOUSE_MOTION => {
                        let m = e.motion;
                        u.mx = m.x * sx;
                        u.my = m.y * sy;
                        if m.xrel.abs() + m.yrel.abs() > 1. {
                            u.pad = false
                        }
                        if u.screen == Play {
                            g.look(m.xrel * 0.0024, m.yrel * 0.0024)
                        }
                    }
                    SDL_EVENT_MOUSE_WHEEL if u.screen == Pack && g.pack.pages() > 1 => {
                        u.cycle_pack(g, if e.wheel.y > 0. { -1 } else { 1 })
                    }
                    SDL_EVENT_MOUSE_WHEEL if u.screen == Fieldwork => {
                        u.field_change(g, 0, if e.wheel.y > 0. { -1 } else { 1 })
                    }
                    SDL_EVENT_MOUSE_WHEEL if u.screen == Play => {
                        u.pad = false;
                        g.slot = (g.slot + if e.wheel.y > 0. { 7 } else { 1 }) % 8;
                        g.progress = 0.
                    }
                    SDL_EVENT_MOUSE_BUTTON_DOWN => {
                        u.pad = false;
                        if u.screen != Play {
                            u.mx = e.button.x * sx;
                            u.my = e.button.y * sy;
                            match u.click(
                                g,
                                e.button.button as i32 == SDL_BUTTON_RIGHT,
                                SDL_GetModState().0 & SDL_KMOD_SHIFT.0 != 0,
                            ) {
                                -1 => self.running = false,
                                1 => self.show(g, u, Play),
                                _ => {}
                            }
                        } else {
                            match e.button.button as i32 {
                                SDL_BUTTON_LEFT => {
                                    self.primary = true;
                                    if g.pack.creative || g.held() == SHEARS || g.target().is_some()
                                    {
                                        self.primary_consumed = g.primary(0.);
                                    }
                                }
                                SDL_BUTTON_RIGHT => {
                                    self.secondary = true;
                                    self.last_use = true;
                                    if !self.primary {
                                        self.use_item(g, u)
                                    }
                                }
                                SDL_BUTTON_MIDDLE => {
                                    let hit = g.aim();
                                    if hit.id != AIR {
                                        g.select(hit.id)
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    SDL_EVENT_MOUSE_BUTTON_UP => match e.button.button as i32 {
                        SDL_BUTTON_LEFT => {
                            if u.screen == Pack {
                                u.mx = e.button.x * sx;
                                u.my = e.button.y * sy;
                                u.pack_release(g);
                            }
                            self.primary = false;
                            self.primary_consumed = false;
                            g.progress = 0.
                        }
                        SDL_BUTTON_RIGHT => self.secondary = false,
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
    }
    pub fn simulate(&mut self, g: &mut Game, u: &mut Ui, dt: f32) {
        if u.screen != Play {
            if u.screen == Workshop {
                g.production(dt)
            }
            g.ttl -= dt;
            return;
        }
        let mut count = 0;
        let keys = unsafe { SDL_GetKeyboardState(&mut count) };
        let key = |k: Key| {
            !keys.is_null() && k.0 >= 0 && k.0 < count && unsafe { *keys.add(k.0 as usize) }
        };
        let l = self.stick(Axis::LEFTX, Axis::LEFTY);
        let r = self.stick(Axis::RIGHTX, Axis::RIGHTY);
        let (rt, lt) = (
            self.axis(Axis::RIGHT_TRIGGER),
            self.axis(Axis::LEFT_TRIGGER),
        );
        if rt < 0.2 && lt < 0.2 {
            self.armed = true
        }
        if l.length() + r.length() > 0.02 || rt > 0.32 || lt > 0.32 {
            u.pad = true
        }
        let speed = dt * (1.05 + 2.25 * r.length());
        g.look(r.x * speed, r.y * speed * 0.79);
        let input = Input {
            forward: (key(Key::W) as i32 - key(Key::S) as i32) as f32 - l.y,
            strafe: (key(Key::D) as i32 - key(Key::A) as i32) as f32 + l.x,
            jump: key(Key::SPACE) || self.down(Button::SOUTH),
            guard: key(Key::Q) || self.down(Button::EAST),
            climb: key(Key::R) || self.down(Button::NORTH),
            sprint: key(Key::LSHIFT) || self.sprint,
            descend: key(Key::LCTRL) || self.down(Button::EAST),
        };
        let n = ((dt * 120.).ceil() as i32).max(1);
        for _ in 0..n {
            g.tick(input, dt / n as f32)
        }
        let attack = self.primary || (self.armed && rt > 0.32);
        if attack {
            if !self.primary_consumed {
                self.primary_consumed = g.primary(dt);
            }
        } else {
            self.primary_consumed = false;
            g.progress = 0.
        }
        let use_now = self.secondary || (self.armed && lt > 0.32);
        self.cooldown -= dt;
        if use_now && !attack && (!self.last_use || (self.repeat && self.cooldown <= 0.)) {
            self.use_item(g, u)
        }
        self.last_use = use_now;
    }
}

// This uses the same SDL events and polling as normal play. No real device is driven.
pub fn verify_controller(c: &mut Controls, u: &mut Ui, g: &mut Game) -> Result<()> {
    unsafe {
        c.disconnect();
        SDL_FlushEvents(SDL_EVENT_FIRST.0, SDL_EVENT_LAST.0);
        let mut desc = SDL_VirtualJoystickDesc::default();
        desc.version = size_of::<SDL_VirtualJoystickDesc>() as u32;
        desc.r#type = SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16;
        desc.name = c"Ochre virtual controller".as_ptr();
        desc.naxes = SDL_GAMEPAD_AXIS_COUNT.0 as u16;
        desc.nbuttons = SDL_GAMEPAD_BUTTON_COUNT.0 as u16;
        let id = SDL_AttachVirtualJoystick(&desc);
        let joy = SDL_OpenJoystick(id);
        ensure!(!joy.is_null(), "Virtual joystick: {}", error());
        macro_rules! pump {
            () => {{
                SDL_UpdateJoysticks();
                c.pump(g, u);
            }};
        }
        macro_rules! press {
            ($b:ident) => {{
                for value in [true, false] {
                    ensure!(SDL_SetJoystickVirtualButton(joy, Button::$b.0, value));
                    pump!();
                }
            }};
        }
        macro_rules! axis {
            ($a:ident,$v:expr) => {{
                ensure!(SDL_SetJoystickVirtualAxis(joy, Axis::$a.0, $v));
                pump!();
            }};
        }
        pump!();
        ensure!(c.matches(id), "Controller not detected");
        axis!(LEFT_TRIGGER, -32768);
        axis!(RIGHT_TRIGGER, -32768);
        press!(SOUTH);
        ensure!(u.screen == Play);
        press!(START);
        press!(NORTH);
        ensure!(g.auto_step);
        press!(NORTH);
        ensure!(!g.auto_step);
        press!(RIGHT_SHOULDER);
        ensure!(!g.enhanced_lighting);
        press!(RIGHT_SHOULDER);
        ensure!(g.enhanced_lighting);
        press!(WEST);
        ensure!(g.pack.creative);
        press!(SOUTH);
        press!(DPAD_RIGHT);
        ensure!(g.flying);
        press!(WEST);
        press!(RIGHT_SHOULDER);
        press!(SOUTH);
        ensure!(g.held() == SOIL);
        press!(LEFT_SHOULDER);
        press!(LEFT_SHOULDER);
        press!(SOUTH);
        ensure!(g.held() == EGG + 35);
        press!(RIGHT_SHOULDER);
        press!(RIGHT_SHOULDER);
        press!(SOUTH);
        ensure!(g.held() == SOIL);
        press!(START);
        press!(WEST);
        press!(SOUTH);
        ensure!(!g.pack.creative && !g.flying && g.held() == WOODPICK);
        press!(WEST);
        ensure!(u.screen == Pack);
        press!(DPAD_UP);
        press!(DPAD_UP);
        press!(DPAD_UP);
        press!(DPAD_UP);
        press!(RIGHT_SHOULDER);
        press!(DPAD_DOWN);
        press!(SOUTH);
        ensure!(g.pack.slots[16].n == 4 && g.layout_valid());
        press!(DPAD_UP);
        press!(SOUTH);
        press!(DPAD_DOWN);
        press!(SOUTH);
        ensure!(g.pack.slots[16].n == 8 && g.layout_valid());
        press!(DPAD_DOWN);
        press!(DPAD_DOWN);
        press!(DPAD_DOWN);
        press!(DPAD_RIGHT);
        press!(SOUTH);
        ensure!(g.held() == SPADE);
        press!(SOUTH);
        ensure!(u.carry.is_none());
        press!(WEST);
        press!(SOUTH);
        ensure!(g.bag[PINE] == 5 && g.bag[PLANKS] == 20);
        press!(EAST);
        press!(BACK);
        ensure!(u.screen == Journal);
        press!(EAST);
        press!(WEST);
        press!(RIGHT_STICK);
        ensure!(u.screen == Fieldwork);
        press!(DPAD_RIGHT);
        press!(RIGHT_SHOULDER);
        press!(SOUTH);
        ensure!(g.eco.selected == 9);
        press!(EAST);
        press!(WEST);
        press!(NORTH);
        ensure!(u.screen == Wardrobe);
        press!(DPAD_RIGHT);
        ensure!(g.outfit.0[0] == 1);
        press!(DPAD_UP);
        press!(DPAD_UP);
        press!(DPAD_LEFT);
        ensure!(g.outfit.0[12] == 3, "Controller failed to equip gauntlets");
        press!(EAST);
        press!(WEST);
        press!(BACK);
        ensure!(u.screen == Workshop);
        press!(RIGHT_SHOULDER);
        press!(DPAD_DOWN);
        press!(SOUTH);
        ensure!(u.tab == 1 && g.shop.chopped == 2);
        press!(LEFT_SHOULDER);
        press!(EAST);
        press!(WEST);
        press!(LEFT_STICK);
        ensure!(u.screen == Play && g.third);
        let slot = g.slot;
        press!(RIGHT_SHOULDER);
        ensure!(g.slot == (slot + 1) % 8);
        let start = g.pos;
        let yaw = g.yaw;
        axis!(LEFTY, -22000);
        axis!(RIGHTX, 24000);
        c.simulate(g, u, 0.08);
        ensure!(g.pos.distance(start) > 0.1 && g.yaw != yaw);
        axis!(LEFTY, 0);
        axis!(RIGHTX, 0);
        g.home();
        g.pitch = -1.56;
        g.select(SPADE);
        c.simulate(g, u, 0.016);
        let h = g.aim();
        ensure!(h.id == GRASS);
        axis!(RIGHT_TRIGGER, 32767);
        c.simulate(g, u, 0.32);
        ensure!(g.world.at(h.pos) == AIR);
        axis!(RIGHT_TRIGGER, -32768);
        SDL_SetJoystickVirtualButton(joy, Button::SOUTH.0, true);
        pump!();
        g.select(PLANKS);
        axis!(LEFT_TRIGGER, 32767);
        c.simulate(g, u, 0.01);
        ensure!(g.world.at(h.pos) == PLANKS);
        // A sheep in front of a station takes priority over opening or breaking it.
        axis!(LEFT_TRIGGER, -32768);
        ensure!(SDL_SetJoystickVirtualButton(joy, Button::SOUTH.0, false));
        pump!();
        let mut pen = Game::default();
        pen.toggle_creative();
        pen.select(SHEARS);
        pen.pos = v3(0.5, 170., 0.5);
        pen.yaw = 0.;
        pen.pitch = -0.36;
        for z in -4..=0 {
            pen.world.set(i3(0, 169, z), GRASS);
        }
        pen.world.set(i3(0, 170, -4), HEARTH);
        pen.eco
            .animals
            .push(crate::ecology::Animal::new(1, 1, v3(0.5, 170., -2.)));
        pen.eco.serial = 1;
        c.simulate(&mut pen, u, 0.005);
        ensure!(pen.aim().id == HEARTH);
        axis!(LEFT_TRIGGER, 32767);
        c.simulate(&mut pen, u, 0.005);
        ensure!(u.screen == Play && pen.eco.animals[0].regrow > 0.);
        axis!(LEFT_TRIGGER, -32768);
        c.simulate(&mut pen, u, 0.005);
        pen.eco.animals[0].regrow = 0.;
        axis!(RIGHT_TRIGGER, 32767);
        c.simulate(&mut pen, u, 0.005);
        ensure!(pen.eco.animals[0].regrow > 0. && pen.eco.count("Wool") == 0);
        pen.eco.animals.clear();
        c.simulate(&mut pen, u, 0.05);
        ensure!(
            pen.aim().id == HEARTH,
            "Held shears broke the block behind the sheep"
        );
        axis!(RIGHT_TRIGGER, -32768);
        c.simulate(&mut pen, u, 0.005);
        pen.toggle_creative();
        pen.give(SHEARS, 1);
        pen.select(SHEARS);
        for (button, kind, wool) in [(SDL_BUTTON_LEFT, 1, 2), (SDL_BUTTON_RIGHT, 36, 4)] {
            pen.eco.animals = vec![crate::ecology::Animal::new(1, kind, v3(0.5, 170., -2.))];
            // A quick click can start and end between simulation frames.
            for event in [SDL_EVENT_MOUSE_BUTTON_DOWN, SDL_EVENT_MOUSE_BUTTON_UP] {
                let mut e: SDL_Event = std::mem::zeroed();
                e.r#type = event.0;
                e.button.button = button as u8;
                ensure!(SDL_PushEvent(&mut e));
            }
            c.pump(&mut pen, u);
            ensure!(u.screen == Play && pen.eco.count("Wool") == wool);
        }
        // The Places tab is accessible from either end of the field guide.
        u.field_tab = 0;
        press!(WEST);
        press!(RIGHT_STICK);
        press!(DPAD_LEFT);
        ensure!(u.screen == Fieldwork && u.field_tab == 8);
        let from = g.pos;
        press!(SOUTH);
        ensure!(g.message.contains("Clover Bend") && g.pos == from);
        g.toggle_creative();
        press!(WEST);
        ensure!(g.residents.len() == 3 && g.pos.distance(from) > 50.);
        press!(EAST);
        g.toggle_creative();
        g.pos = g.residents[1].pos + V::Z * 2.4;
        g.pitch = -0.29;
        g.yaw = 0.;
        g.give(BARLEY, 3);
        let meals = g.quantity(STEW);
        c.simulate(g, u, 0.01);
        axis!(LEFT_TRIGGER, 32767);
        c.simulate(g, u, 0.01);
        ensure!(g.quantity(STEW) == meals + 1, "LT failed to trade");
        g.home();
        g.tick_residents(0.);
        ensure!(g.residents.is_empty());
        ensure!(SDL_DetachVirtualJoystick(id));
        pump!();
        SDL_CloseJoystick(joy);
        ensure!(
            c.pad.is_null() && u.screen == Pause,
            "Disconnect didn't pause"
        );
    }
    Ok(())
}
