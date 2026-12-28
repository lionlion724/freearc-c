# FitGirl-oriented native ARM64 profile

This profile is a compatibility starting point, not a bundled decoder collection.

- FreeArc-c already reads FitGirl/FA_Protect archives using the custom reflected CRC-32 polynomial 0x0895171b.
- SREP v1-v4 is already built into FreeArc-c and runs natively on Linux ARM64.
- Legacy FitGirl XTool streams may use the old XTOOL_PRECOMP framing. The bundled cls-xtool.so uses FreeArc-c's newer XTPK framing and is not a drop-in decoder for those legacy streams.
- To use a compatible ARM64 XTool CLI supplied separately, the example [External compressor:xtool] below uses the historical stdin/stdout interface. Invoke unarc with --external-codecs=xtool so the legacy external decoder wins over cls-xtool.so.
- No proprietary LOLZ, Magic2, Razor, or Oodle decoder is included here. They need a genuine Linux AArch64 implementation (or a separately supplied native CLI). x86/x64 Windows executables and DLL files are not native ARM64 codecs; Wine/emulation does not make them native.

Build FreeArc-c and its native CLS plugins for ARM64:

```bash
make arm64
make -C cls arm64
```

Install cls-xtool.so beside arc / unarc for archives using the XTPK-compatible XTool port, and install any external AArch64 CLI tools beside the binaries or on PATH.

Example extraction:

```bash
unarc x --crc-poly=0x0895171b --external-codecs=xtool \
  -cfg=/path/to/fitgirl-arm64.ini -dp=/path/to/game \
  /path/to/fitgirl-repack/fg-01.bin
```

For packs containing only the standard FreeArc methods plus SREP, omit --external-codecs=xtool; the built-in ARM64 decoders are preferred automatically.

The xtool command line below follows the legacy XTool stream protocol used by some repacks. It is intentionally not enabled by default: only use it with an ARM64 build that can decode those exact legacy streams. A newer cls-xtool.so alone is not sufficient.
