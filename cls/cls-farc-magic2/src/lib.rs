//! Native ARM64 FreeArc CLS adapter for farc-core's pure-Rust Magic2/LOLZ decoder.
//!
//! The plugin exposes the existing `magic2` method name as `cls-magic2.so`.
//! It does not implement Oodle/Doodle methods or the optional LOLZ modes that
//! farc-core currently reports as unsupported.

use std::sync::OnceLock;

use farc_core::{CodecDecoder, CodecRegistry, FarcError};

#[path = "../../cls-precomp2/src/freearc_cls.rs"]
pub mod freearc_cls;

use freearc_cls::{ClsError, ClsHost, ClsPlugin};

static CODECS: OnceLock<CodecRegistry> = OnceLock::new();

fn codecs() -> &'static CodecRegistry {
    CODECS.get_or_init(CodecRegistry::with_builtins)
}

fn map_codec_error(err: &FarcError) -> ClsError {
    match err.root_cause() {
        FarcError::UnsupportedCodec(_) | FarcError::InvalidMethodChain { .. } => {
            ClsError::NotImplemented
        }
        FarcError::Io(io) if io.kind() == std::io::ErrorKind::OutOfMemory => {
            ClsError::NotEnoughMemory
        }
        FarcError::Io(io) if io.kind() == std::io::ErrorKind::Unsupported => {
            ClsError::NotImplemented
        }
        _ => ClsError::BadCompressedData,
    }
}

struct Magic2Plugin;

impl ClsPlugin for Magic2Plugin {
    const ID: &'static str = "farc.magic2.rust";
    const VERSION: &'static str = "0.1.0";
    const THREAD_SAFE: bool = true;
    const STREAM_MODE: std::ffi::c_int =
        freearc_cls::CLS_MODE_STREAMING
        | freearc_cls::CLS_MODE_WHOLE_FILE
        | freearc_cls::CLS_MODE_DETERMINISTIC;

    fn prepare(host: &ClsHost, _params: &str) -> Result<(), ClsError> {
        // LOLZ/Magic2 is a transform and may expand its input considerably.
        host.set_expand_data(true)
    }

    fn compress(_host: &ClsHost, _params: &str) -> Result<(), ClsError> {
        Err(ClsError::OnlyDecompress)
    }

    fn decompress(host: &ClsHost, _params: &str) -> Result<(), ClsError> {
        let decoder = codecs()
            .get("magic2")
            .map_err(|_| ClsError::NotImplemented)?;

        let mut input = host.stream();
        let mut output = host.stream();

        decoder
            .decode(&mut input, &mut output, &[], None)
            .map(|_| ())
            .map_err(|err| map_codec_error(&err))
    }
}

freearc_cls::export_cls!(Magic2Plugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic2_alias_resolves_to_a_native_decoder() {
        let decoder = codecs().get("magic2").expect("Magic2 alias is registered");
        assert!(decoder.info().available);
    }
}
