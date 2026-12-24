# Short commands for working on Zcenery.
#   make run   start the console app on this computer (Linux or Mac)
#   make run-studio  start Zcenery Studio on this computer
#   make studio  pack Zcenery Studio for this computer: .deb + AppImage on Linux, .dmg on a Mac,
#              a setup .exe on Windows, into target/studio (D175, docs/studio.md)
#   make test  the same checks as CI
#   make wing-firmware  build the wing's Pico firmware into target/wing (D193): the .bin files
#              the console sends to the wing, and the .elf files for a first flash
#   make iso   build the app and the live .iso in a container, into vm/ (= bash os/build-iso.sh)
#   make vm    make iso, then start it in VirtualBox (Mac)
#   make update  a signed console update for a USB stick into vm/zcenery-update (= bash os/update.sh, D208)
#   make pi    build the Raspberry Pi 5 image into vm/ (= bash os/build-pi.sh, D182)
#   make boot-test  make iso, then start it in QEMU with two screens and check it (Linux, D171)
#   make usb   build, then write it to a USB stick you pick (= bash os/write-usb.sh, no make needed)
#   make release-build  build the console image for a release and boot test it
#   make release  publish the image and the Windows Studio installer on GitHub (= bash os/release.sh)
#   make site  serve the website (with its library if Node.js 22.6+ is installed) on http://localhost:8080
#   make deploy  update the live website: build here, send over SSH, check it answers (= bash infra/deploy.sh)
#   make deploy-test  put the committed code on the test copy at test.<host> (= bash infra/deploy-test.sh)
#   make image  build the website image here and push it to ghcr.io (= bash infra/image.sh)
#   make demo  build or update the website demo on Kubernetes at Hetzner (= bash infra/up.sh, see infra/README.md)
#   make demo-down  back it up and remove it, so it costs nothing (= bash infra/down.sh)
#   make company  domain, DNS, email records and backup storage on Cloudflare (infra/company, see its README)
# Docker keeps the Rust build and the downloaded Debian packages in volumes, so the second build is faster.


comma := ,

.PHONY: run run-studio studio studio-arm64 test wing-firmware iso vm boot-test usb release-build release update site image deploy deploy-test demo demo-down company

run:
	cargo run -p lc-app

# Zcenery Studio on this computer, without packing it.
run-studio:
	cargo run -p lc-studio

studio:
	cargo install cargo-packager --locked --version 0.11.8
	cargo packager -p lc-studio --release -f $(if $(filter Darwin,$(shell uname)),dmg,deb$(comma)appimage)

# Studio for a Raspberry Pi 4/5 or another 64-bit ARM Linux computer (D188): an arm64 .deb,
# built on this x86_64 Linux computer (needs gcc-aarch64-linux-gnu). On the Pi itself,
# `make studio` makes it too.
studio-arm64:
	cargo install cargo-packager --locked --version 0.11.8
	rustup target add aarch64-unknown-linux-gnu
	CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc cargo build --release -p lc-studio --target aarch64-unknown-linux-gnu
	CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc cargo packager -p lc-studio --release --target aarch64-unknown-linux-gnu -f deb

test:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	cargo test --locked
	node --test apps/web/tests/*.test.mjs
	cd apps/server && ([ -d node_modules ] || npm ci --no-audit --no-fund) && npm run check && npm test

# The console looks for programmer.bin and fader-module.bin in /usr/share/zcenery/wing
# (or $$ZCENERY_WING_FIRMWARE) to offer Settings > Wing > Update wing firmware.
wing-firmware:
	rustup target add thumbv6m-none-eabi
	rustup component add llvm-tools
	cd firmware && cargo build --release
	mkdir -p target/wing
	for board in programmer fader-module bootloader; do \
		cp firmware/target/thumbv6m-none-eabi/release/zcenery-$$board target/wing/$$board.elf; \
	done
	for board in programmer fader-module; do \
		$$(rustc --print sysroot)/lib/rustlib/$$(rustc -vV | sed -n 's/host: //p')/bin/llvm-objcopy -O binary \
			target/wing/$$board.elf target/wing/$$board.bin; \
	done

iso:
	bash os/build-iso.sh

pi:
	bash os/build-pi.sh

boot-test: iso
	bash os/boot-test.sh vm/zcenery-live-amd64.iso

vm: iso
	vm/start-zcenery.command

usb:
	bash os/write-usb.sh

release-build:
	bash os/release-build.sh

release:
	bash os/release.sh

update:
	bash os/update.sh $(NOTES)

site:
	bash apps/web/serve.sh

image:
	bash infra/image.sh

deploy:
	bash infra/deploy.sh

deploy-test:
	bash infra/deploy-test.sh

demo:
	bash infra/up.sh

demo-down:
	bash infra/down.sh

company:
	terraform -chdir=infra/company init -upgrade
	terraform -chdir=infra/company apply
