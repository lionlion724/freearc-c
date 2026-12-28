# Native ARM64 Magic2 / LOLZ CLS plugin

This optional plugin adapts the pure-Rust `LolzCodec` in
[`Enn3Developer/farc`](https://github.com/Enn3Developer/farc) to FreeArc-c's
64-bit CLS interface. The upstream decoder is dual-licensed MIT OR Apache-2.0;
the adapter uses this repository's GPL-2.0-only CLS SDK.

It registers under the existing FreeArc method name `magic2`, so archives do
not need a rewritten method chain or an `arc.ini` override.

## Build natively on Linux ARM64

Run from the FreeArc-c repository root:

```bash
make -C cls farc-magic2-arm64
cp cls/build/linux-arm64/cls-magic2.so build/linux-arm64/
```

The Rust build downloads the published `farc-core` 1.3.0 crate and compiles it
for the host AArch64 system. Rust 1.85+ and Cargo must already be installed.

To reduce LOLZ's parallel chunk workers on a memory-constrained device, set
`FARC_LOLZ_THREADS` before starting `unarc` (the upstream decoder defaults
to at most 8 workers):

```bash
FARC_LOLZ_THREADS=2 ./build/linux-arm64/unarc x \
  --crc-poly=0x0895171b -dp/mnt -w/zram -o+ \
  /path/to/fg-01.bin
```

The plugin currently covers the upstream `magic2` / LOLZ v22c4b decoder modes.
The upstream decoder still returns unsupported for some legacy modes
(`cm`, `ldmf`, and nonzero `rolz` modes).

FreeArc-c serializes calls to this plugin so separate blocks do not each start
an independent LOLZ worker pool at the same time. The decoder itself can still
use multiple workers inside one call; set `FARC_LOLZ_THREADS=1` or `2` to
control that pool on a memory-constrained device. FreeArc's `-ld` memory
limit is not currently translated into a hard cap for this Rust decoder.

**This plugin does not implement `doodle5k` or Oodle.** A method chain that
contains both `doodle5k` and `magic2` will still require a separate decoder
for `doodle5k`; this plugin only supplies the Magic2 stage.
