# FitGirl-oriented native ARM64 profile

This profile is a compatibility starting point, not a bundled decoder collection.

- FreeArc-c reads FitGirl/FA_Protect archives using the custom reflected CRC-32 polynomial `0x0895171b`.
- SREP v1-v4 is built into FreeArc-c and runs natively on Linux ARM64.
- A new optional `cls-magic2.so` plugin wraps the pure-Rust LOLZ/Magic2 decoder from [Enn3Developer/farc](https://github.com/Enn3Developer/farc). It covers the upstream decoder's supported Magic2/LOLZ v22c4b modes; legacy `cm`, `ldmf`, and nonzero `rolz` modes remain unsupported by that decoder.
- `doodle5k` is still not implemented by this profile. It appears to be a Doodle/Oodle-family stage, but must be treated as a separate decoder requirement. The XTool plugin's optional Oodle path is not a general replacement for a standalone `doodle5k` method.
- Legacy FitGirl XTool streams may use the old XTOOL_PRECOMP framing. The bundled `cls-xtool.so` uses FreeArc-c's newer XTPK framing and is not a drop-in decoder for those legacy streams.
- To use a compatible ARM64 XTool CLI supplied separately, the example [External compressor:xtool] below uses the historical stdin/stdout interface. Invoke `unarc` with `--external-codecs=xtool` so the legacy external decoder wins over `cls-xtool.so`.
- No proprietary LOLZ, Razor, or Oodle binaries are bundled. x86/x64 Windows executables and DLL files are not native ARM64 codecs; Wine/emulation does not make them native.

Build FreeArc-c and its native CLS plugins for ARM64:

```bash
make arm64
make -C cls arm64
make -C cls farc-magic2-arm64
cp cls/build/linux-arm64/cls-magic2.so build/linux-arm64/
```

The Magic2 plugin serializes separate block invocations to avoid concurrent large worker pools. It uses the upstream `FARC_LOLZ_THREADS` environment variable to limit workers inside one decoder call; set `FARC_LOLZ_THREADS=1` or `2` for a lower-memory run. This does not make FreeArc-c's `-ld` limit a hard cap for the Rust decoder.

Install `cls-xtool.so` beside `arc` / `unarc` for archives using the XTPK-compatible XTool port, and install any external AArch64 CLI tools beside the binaries or on PATH.

Example extraction of archives whose codecs are all available:

```bash
unarc x --crc-poly=0x0895171b \
  -cfg=/path/to/fitgirl-arm64.ini -dp=/path/to/game \
  /path/to/fitgirl-repack/fg-01.bin
```

For the current RDR2 sample, the method chain includes `doodle5k+srep:m3yf+magic2`. The Magic2 plugin supplies only the `magic2` stage; extraction will still stop until a compatible `doodle5k` decoder is available.

The XTool command line below follows the legacy XTool stream protocol used by some repacks. It is intentionally not enabled by default: only use it with an ARM64 build that can decode those exact legacy streams. A newer `cls-xtool.so` alone is not sufficient.
