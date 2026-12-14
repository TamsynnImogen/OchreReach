.PHONY: all check smoke
all:
	cargo build --release --locked
	install -m755 target/release/ochre-reach ochre-reach.new
	mv -f ochre-reach.new ochre-reach
check:
	cargo test --release --locked
smoke: all
	SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy ./ochre-reach --smoke target/captures
