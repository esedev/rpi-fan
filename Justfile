# list of recipes
_default:
    just --list

alias b := build

RUSTCFLAGS := "-Zlocation-detail=none -Zfmt-debug=none"
BUILDFLAGS := "-Z build-std=std,panic_abort -Z build-std-features=panic_immediate_abort"
cargo :="cargo"
toolchain := "default"
binname := "rpi-fan"

build: (_bb "aarch64-unknown-linux-gnu")

build-nightly:
    just toolchain=nightly build

watch-temp:
    watch -d -n 1 "cat /sys/devices/virtual/thermal/thermal_zone0/temp"

run-bench:
    sysbench --test=cpu --threads=4 --cpu-max-prime=10000000 run

_rr:
    cargo run -r --target aarch64-unknown-linux-gnu -- ctrl

_bb T cc=cargo tt=toolchain: (_run_build cc tt T)
_run_build CMD TC TARGET:
    @just _run_build_{{TC}} {{CMD}} {{TARGET}}
_run_build_default CMD TARGET:
    {{CMD}} build --release --target {{TARGET}}
_run_build_nightly CMD TARGET:
    env RUSTFLAGS="{{RUSTCFLAGS}}" {{CMD}} +nightly build {{BUILDFLAGS}} --release --target {{TARGET}}
_sz:
    -@du -h "target/aarch64-unknown-linux-gnu/release/{{binname}}"
