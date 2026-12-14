use crate::{game::Game, ids::*, mesh::*, world::*};
use anyhow::{Context, Result, ensure};
use std::{
    io::{BufReader, Write},
    path::Path,
};
use wgpu::{util::DeviceExt, *};

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
type Pipeline = (RenderPipeline, BindGroup);
pub struct Renderer {
    pub device: Device,
    pub queue: Queue,
    pub format: TextureFormat,
    pub scene: Scene,
    camera: Buffer,
    shadow: Pipeline,
    sky: Pipeline,
    terrain: Pipeline,
    ui: Pipeline,
    map: TextureView,
    depth: TextureView,
    extent: (u32, u32),
}
fn texture(
    d: &Device,
    w: u32,
    h: u32,
    layers: u32,
    format: TextureFormat,
    usage: TextureUsages,
    mips: u32,
) -> Texture {
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: layers,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
fn depth(d: &Device, w: u32, h: u32) -> TextureView {
    texture(
        d,
        w,
        h,
        1,
        DEPTH,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        1,
    )
    .create_view(&Default::default())
}
const SIDE: usize = 32;
const MIPS: u32 = SIDE.ilog2() + 1;

// Only the underlying material IDs are serialized. Flowers, tools and spawn
// eggs use the atlas space left free by the fully modelled crop stages.
pub(crate) fn sprite(item: usize, color: u32) -> Option<usize> {
    match item {
        STONEPICK if color == 0xd3784e => Some(SEEDLING),
        STONEPICK if color == 0xefa73e => Some(SHOOT),
        WOODPICK..FIELD | BLOOM..SEEDLING => Some(item),
        IRON_PICK..ITEM_END => Some(CROP + item - IRON_PICK),
        _ => None,
    }
}
const GRAIN: usize = CROP + (ITEM_END - IRON_PICK);
pub(crate) const EMBLEM: usize = GRAIN + 1;
const LAYERS: usize = NATURE_END + (LEAF - LOG);
fn tile_path(layer: usize) -> Option<String> {
    let slug = |name: &str| {
        name.to_ascii_lowercase()
            .replace(|c: char| !c.is_ascii_alphanumeric(), "_")
    };
    let path = match layer {
        0..=EYE => format!("textures/{}", &IDS[layer][6..]),
        LAVA | SOIL..BLOOM | LOG..NATURE_END => {
            format!("textures/{}", slug(&crate::content::mat(layer).name))
        }
        BLOOM..SEEDLING => format!("icons/{}", slug(&crate::content::mat(layer).name)),
        SEEDLING => "icons/copper_pick".into(),
        SHOOT => "icons/bronze_pick".into(),
        CROP..GRAIN => format!(
            "icons/{}",
            slug(&crate::content::mat(IRON_PICK + layer - CROP).name)
        ),
        GRAIN => "textures/grain".into(),
        EMBLEM => "icons/ochre_reach".into(),
        NATURE_END..LAYERS => format!(
            "textures/{}_end",
            slug(crate::forest::TREES[layer - NATURE_END].name)
        ),
        _ => return None,
    };
    Some(path + ".png")
}

fn pixels(path: &Path) -> Result<Vec<u8>> {
    decode_png(BufReader::new(std::fs::File::open(path)?))
}
fn decode_png(reader: impl std::io::BufRead + std::io::Seek) -> Result<Vec<u8>> {
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let side = reader.info().width as usize;
    ensure!(
        reader.info().width == reader.info().height && matches!(side, 16 | 32),
        "Expected a 16x16 or 32x32 PNG"
    );
    let mut raw = [0u8; SIDE * SIDE * 4];
    let info = reader.next_frame(&mut raw)?;
    ensure!(
        matches!(info.color_type, png::ColorType::Rgba | png::ColorType::Rgb),
        "Expected RGB or RGBA"
    );
    let channels = info.color_type.samples();
    let mut bytes = Vec::with_capacity(SIDE * SIDE * 4);
    for y in (0..SIDE).rev() {
        for x in 0..SIDE {
            let p = (y * side / SIDE * side + x * side / SIDE) * channels;
            bytes.extend_from_slice(&raw[p..p + 3]);
            bytes.push(if channels == 4 { raw[p + 3] } else { 255 });
        }
    }
    Ok(bytes)
}
fn atlas(root: &Path, d: &Device, q: &Queue) -> Result<TextureView> {
    let image = texture(
        d,
        SIDE as u32,
        SIDE as u32,
        LAYERS as u32,
        COLOR,
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        MIPS,
    );
    let pack = std::env::var_os("OCHRE_PACK").map(std::path::PathBuf::from);
    for layer in 0..LAYERS {
        let Some(file) = tile_path(layer) else {
            continue;
        };
        let path = pack
            .as_ref()
            .map(|p| p.join(&file))
            .filter(|p| p.is_file())
            .unwrap_or_else(|| root.join("mods/ochre").join(&file));
        let mut bytes = pixels(&path).with_context(|| path.display().to_string())?;
        for mip in 0..MIPS {
            let n = SIDE >> mip;
            q.write_texture(
                TexelCopyTextureInfo {
                    texture: &image,
                    mip_level: mip,
                    origin: Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: TextureAspect::All,
                },
                &bytes,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(n as u32 * 4),
                    rows_per_image: None,
                },
                Extent3d {
                    width: n as u32,
                    height: n as u32,
                    depth_or_array_layers: 1,
                },
            );
            let mut next = vec![];
            for y in 0..n / 2 {
                for x in 0..n / 2 {
                    for c in 0..4 {
                        let i = (y * n + x) * 8 + c;
                        next.push(
                            ([i, i + 4, i + 4 * n, i + 4 * n + 4]
                                .iter()
                                .map(|&j| bytes[j] as u32)
                                .sum::<u32>()
                                .saturating_add(2)
                                / 4) as u8,
                        )
                    }
                }
            }
            bytes = next;
        }
    }
    Ok(image.create_view(&Default::default()))
}
impl Renderer {
    pub fn new(
        instance: &Instance,
        surface: Option<&Surface>,
        root: &Path,
        glyphs: &[u8],
    ) -> Result<Self> {
        let adapter =
            futures_lite::future::block_on(instance.request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                ..Default::default()
            }))?;
        eprintln!("Renderer: {}", adapter.get_info().name);
        let (d, q) =
            futures_lite::future::block_on(adapter.request_device(&DeviceDescriptor::default()))?;
        let format = surface
            .map(|s| {
                s.get_capabilities(&adapter)
                    .formats
                    .into_iter()
                    .find(|f| !f.is_srgb())
                    .unwrap_or(TextureFormat::Bgra8UnormSrgb)
            })
            .unwrap_or(COLOR);
        let camera = d.create_buffer(&BufferDescriptor {
            label: None,
            size: 160,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let map = depth(&d, 2048, 2048);
        let tiles = atlas(root, &d, &q)?;
        let font_image = texture(
            &d,
            2048,
            2048,
            1,
            TextureFormat::R8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            1,
        );
        q.write_texture(
            font_image.as_image_copy(),
            glyphs,
            TexelCopyBufferLayout {
                bytes_per_row: Some(2048),
                ..Default::default()
            },
            font_image.size(),
        );
        let font = font_image.create_view(&Default::default());
        let nearest = d.create_sampler(&SamplerDescriptor {
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        });
        let linear = SamplerDescriptor {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        };
        let smooth = d.create_sampler(&linear);
        let shadow_sampler = d.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            ..linear
        });
        let shader = d.create_shader_module(include_wgsl!("shader.wgsl"));
        let make = |vs: &str, fs: Option<&str>, bindings: &[u32]| {
            let geometry = vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2];
            let overlay = vertex_attr_array![0=>Float32x2,1=>Float32x3,2=>Float32x4];
            let layout = [Some(VertexBufferLayout {
                array_stride: if vs == "ui_vs" { 36 } else { 32 },
                step_mode: VertexStepMode::Vertex,
                attributes: if vs == "ui_vs" { &overlay } else { &geometry },
            })];
            let targets = [Some(ColorTargetState {
                format,
                blend: Some(BlendState::ALPHA_BLENDING),
                write_mask: ColorWrites::ALL,
            })];
            let on_top = matches!(vs, "ui_vs" | "sky_vs");
            let pipe = d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout: None,
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: if vs == "sky_vs" { &[] } else { &layout },
                },
                primitive: Default::default(),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(!on_top),
                    depth_compare: Some(if on_top {
                        CompareFunction::Always
                    } else {
                        CompareFunction::Less
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                fragment: fs.map(|name| FragmentState {
                    module: &shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
            });
            let entries: Vec<_> = bindings
                .iter()
                .map(|&binding| BindGroupEntry {
                    binding,
                    resource: match binding {
                        0 => camera.as_entire_binding(),
                        1 => BindingResource::TextureView(&tiles),
                        2 => BindingResource::Sampler(&nearest),
                        3 => BindingResource::TextureView(&map),
                        4 => BindingResource::Sampler(&shadow_sampler),
                        5 => BindingResource::TextureView(&font),
                        _ => BindingResource::Sampler(&smooth),
                    },
                })
                .collect();
            let bind = d.create_bind_group(&BindGroupDescriptor {
                label: Some(vs),
                layout: &pipe.get_bind_group_layout(0),
                entries: &entries,
            });
            (pipe, bind)
        };
        let shadow = make("shadow_vs", None, &[0]);
        let sky = make("sky_vs", Some("sky_fs"), &[0]);
        let terrain = make("terrain_vs", Some("terrain_fs"), &[0, 1, 2, 3, 4]);
        let ui = make("ui_vs", Some("ui_fs"), &[0, 1, 2, 5, 6]);
        Ok(Self {
            depth: depth(&d, 1, 1),
            extent: (1, 1),
            map,
            shadow,
            sky,
            terrain,
            ui,
            device: d,
            queue: q,
            camera,
            format,
            scene: Scene::new(),
        })
    }
    pub fn configure(&self, s: &Surface, w: u32, h: u32) {
        s.configure(
            &self.device,
            &SurfaceConfiguration {
                color_space: Default::default(),
                usage: TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                width: w,
                height: h,
                present_mode: PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        )
    }
    pub fn draw(
        &mut self,
        g: &mut Game,
        output: &Texture,
        time: f32,
        full: bool,
        screen: [f32; 2],
        hud: &[[f32; 9]],
    ) {
        let w = output.width();
        let h = output.height();
        let d = &self.device;
        if self.extent != (w, h) {
            self.depth = depth(d, w, h);
            self.extent = (w, h)
        }
        let eye = g.pose.camera;
        let dir = g.pose.dir;
        let r = dir.cross(V::Y).normalize();
        let up = r.cross(dir);
        let sx = 0.685 * w as f32 / h as f32;
        self.scene.stream(d, &mut g.world, eye, full);
        let water = g.world.submerged(eye);
        let underground = terrain(eye.x.floor() as i32, eye.z.floor() as i32).h as f32 - eye.y > 9.;
        let cave_light = if underground && !water {
            use crate::climate::Biome::*;
            match crate::climate::local(cell(eye), g.eco.season()).0 {
                Crystal => 1.,
                Grotto => 2.,
                RedCaves => 3.,
                Dripstone => 4.,
                _ => 5.,
            }
        } else {
            0.
        };
        // The daylight arc crosses midnight in the expedition clock. At
        // night the second arc is moonlight. The switch happens in twilight.
        let clock = g.eco.clock;
        let night = ramp(410., 475., clock) * (1. - ramp(553., 600., clock));
        let lunar = (448. ..574.).contains(&clock);
        let phase = if lunar {
            (clock - 448.) / 126.
        } else {
            (clock + 26.).rem_euclid(600.) / 474.
        };
        let (alt, az) = (phase * std::f32::consts::PI).sin_cos();
        let light = if g.enhanced_lighting {
            v3(az, 0.23 + alt * 0.91, 0.45).normalize()
        } else {
            sun()
        };
        let lu = light.cross(V::Y).normalize();
        let camera = [
            eye.extend(time).to_array(),
            dir.extend(0.).to_array(),
            r.extend(sx).to_array(),
            up.extend(0.685).to_array(),
            light.extend(0.).to_array(),
            lu.extend(0.).to_array(),
            lu.cross(light).extend(0.).to_array(),
            if water {
                [0.06, 0.37, 0.43, 21.]
            } else if underground {
                [0.035, 0.042, 0.067, 48.]
            } else {
                [1., 0.867, 0.704, 134.]
            },
            [screen[0], screen[1], night, cave_light],
            [
                g.enhanced_lighting as u8 as f32,
                1. - ramp(0.22, 0.73, light.y),
                1. - night,
                ramp(0., 0.16, alt),
            ],
        ];
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::cast_slice(&camera));
        let mut encoder = d.create_command_encoder(&Default::default());
        let actors = creatures(d, g, time);
        let mut visible: Vec<&Mesh> = actors.iter().collect();
        let depth_attachment = |view| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        };
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                depth_stencil_attachment: Some(depth_attachment(&self.map)),
                ..Default::default()
            });
            bind(&mut pass, &self.shadow);
            if let Some(m) = &actors {
                draw_mesh(&mut pass, m, false)
            }
            for &o in &self.scene.order {
                let key = cube(cell(eye)) + o;
                let Some(Some(m)) = self.scene.meshes.get(&key) else {
                    continue;
                };
                let v = (key * 16 + I::splat(8)).as_vec3() - eye;
                if v.length_squared() < 86. * 86. {
                    draw_mesh(&mut pass, m, false)
                }
                let z = v.dot(dir);
                if z > -14.
                    && v.dot(r).abs() < z * sx + 15. * (1. + sx * sx).sqrt()
                    && v.dot(up).abs() < z * 0.685 + 19.
                {
                    visible.push(m)
                }
            }
        }
        let view = output.create_view(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(depth_attachment(&self.depth)),
                ..Default::default()
            });
            bind(&mut pass, &self.sky);
            pass.draw(0..3, 0..1);
            bind(&mut pass, &self.terrain);
            for m in &visible {
                draw_mesh(&mut pass, m, false)
            }
            for m in visible.iter().rev() {
                draw_mesh(&mut pass, m, true)
            }
        }
        // Draw in camera space with a fresh depth buffer so held items never
        // disappear into terrain. HUD glyphs and menus go on top.
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(depth_attachment(&self.depth)),
                ..Default::default()
            });
            if let Some(m) = crate::avatar::hands(d, g, time) {
                bind(&mut pass, &self.terrain);
                draw_mesh(&mut pass, &m, false);
            }
            if !hud.is_empty() {
                let buf = d.create_buffer_init(&util::BufferInitDescriptor {
                    label: Some("HUD"),
                    contents: bytemuck::cast_slice(hud),
                    usage: BufferUsages::VERTEX,
                });
                bind(&mut pass, &self.ui);
                pass.set_vertex_buffer(0, buf.slice(..));
                pass.draw(0..hud.len() as u32, 0..1);
            }
        }
        if let Some(m) = crate::avatar::portrait(d, g, time, screen) {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(depth_attachment(&self.depth)),
                ..Default::default()
            });
            bind(&mut pass, &self.terrain);
            draw_mesh(&mut pass, &m, false);
        }
        self.queue.submit([encoder.finish()]);
    }
    pub fn capture(
        &mut self,
        g: &mut Game,
        screen: [f32; 2],
        hud: &[[f32; 9]],
        path: &Path,
    ) -> Result<()> {
        let t = texture(
            &self.device,
            1280,
            800,
            1,
            COLOR,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            1,
        );
        self.draw(g, &t, 0., true, screen, hud);
        let d = &self.device;
        let b = d.create_buffer(&BufferDescriptor {
            label: None,
            size: 1280 * 800 * 4,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = d.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &b,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(1280 * 4),
                    ..Default::default()
                },
            },
            t.size(),
        );
        self.queue.submit([enc.finish()]);
        b.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        d.poll(PollType::Wait {
            submission_index: None,
            timeout: None,
        })?;
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        writeln!(out, "P6\n1280 800\n255")?;
        for rgba in b.slice(..).get_mapped_range()?.chunks_exact(4) {
            out.write_all(&rgba[..3])?
        }
        out.flush()?;
        Ok(())
    }
}
fn bind(pass: &mut RenderPass, p: &Pipeline) {
    pass.set_pipeline(&p.0);
    pass.set_bind_group(0, &p.1, &[])
}
fn draw_mesh(pass: &mut RenderPass, m: &Mesh, water: bool) {
    let range = if water { m.land..m.total } else { 0..m.land };
    if !range.is_empty() {
        pass.set_vertex_buffer(0, m.buf.slice(..));
        pass.draw(range, 0..1);
    }
}

#[cfg(test)]
mod art_tests {
    use super::*;
    use crate::content::{mat, tile};

    #[test]
    fn supplied_tiles_and_inventory_art_are_complete() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("mods/ochre");
        let mut files = std::collections::HashSet::new();
        for layer in 0..LAYERS {
            let Some(name) = tile_path(layer) else {
                continue;
            };
            let data = pixels(&root.join(&name)).unwrap();
            assert!(files.insert(name.clone()), "duplicate asset {name}");
            assert_eq!(data.len(), SIDE * SIDE * 4);
            let visible = data.chunks_exact(4).filter(|p| p[3] > 0).count();
            if layer != AIR {
                assert!(visible > 0, "{name} is empty");
            }
            if name.starts_with("icons/") || (WOODPICK..FIELD).contains(&layer) {
                assert!(visible < SIDE * SIDE, "{name} lacks transparency");
            }
        }
        for page in 0..crate::inventory::CATEGORIES {
            for &id in crate::inventory::category(page) {
                for y in [0, 1] {
                    let layer = sprite(id, mat(id).rgb).unwrap_or_else(|| tile(id, y));
                    assert!(tile_path(layer).is_some(), "missing {}", mat(id).name);
                }
            }
        }
        assert_ne!(sprite(STONEPICK, 0xd3784e), sprite(STONEPICK, 0xefa73e));
        assert_ne!(tile(LOG, 1), tile(LOG + 1, 1));
    }

    #[test]
    fn legacy_pack_pixels_double_without_bleeding_or_flipping_icons() {
        let mut buf = Vec::new();
        let mut e = png::Encoder::new(&mut buf, 16, 16);
        e.set_color(png::ColorType::Rgb);
        let mut rgb = [0; 16 * 16 * 3];
        rgb[0..3].copy_from_slice(&[12, 34, 56]);
        e.write_header().unwrap().write_image_data(&rgb).unwrap();
        let pixels = decode_png(std::io::Cursor::new(buf)).unwrap();
        for (i, p) in pixels.chunks_exact(4).enumerate() {
            let colored = i % SIDE < 2 && i / SIDE >= SIDE - 2;
            assert_eq!(
                p,
                if colored {
                    [12, 34, 56, 255]
                } else {
                    [0, 0, 0, 255]
                }
            );
        }
    }
}
