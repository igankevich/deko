use crate::MAX_MAGIC_BYTES;

// https://tukaani.org/xz/xz-file-format-1.0.4.txt
#[cfg(feature = "xz")]
pub(crate) const XZ_MAGIC: &[u8] = &[0xfd, b'7', b'z', b'X', b'Z', 0];
// RFC8878
#[cfg(feature = "zstd")]
pub(crate) const ZSTD_MAGIC: &[u8] = &[0x28, 0xb5, 0x2f, 0xfd];
// RFC1952
#[cfg(feature = "flate2")]
pub(crate) const GZ_MAGIC: &[u8] = &[0x1f, 0x8b, 0x08];
// https://en.wikipedia.org/wiki/Bzip2
#[cfg(feature = "bzip2")]
pub(crate) const BZ_MAGIC: &[u8] = b"BZh";

/// Magic bytes of the formats that are detected by a fixed prefix.
const MAGICS: &[&[u8]] = &[
    #[cfg(feature = "xz")]
    XZ_MAGIC,
    #[cfg(feature = "zstd")]
    ZSTD_MAGIC,
    #[cfg(feature = "flate2")]
    GZ_MAGIC,
    #[cfg(feature = "bzip2")]
    BZ_MAGIC,
];

/// Returns `true` if `cmf` and `flg` are the first two bytes of a zlib stream.
///
/// See [RFC1950](https://www.rfc-editor.org/rfc/rfc1950).
#[cfg(feature = "flate2")]
// `is_multiple_of` needs Rust 1.87
#[allow(clippy::manual_is_multiple_of)]
pub(crate) const fn is_zlib_header(cmf: u8, flg: u8) -> bool {
    is_zlib_cmf(cmf) && ((cmf as u16) * 256 + (flg as u16)) % 31 == 0
}

#[cfg(feature = "flate2")]
const fn is_zlib_cmf(cmf: u8) -> bool {
    // compression method is deflate, with a window of at most 32 KiB
    cmf & 0b1111 == 8 && (cmf >> 4) & 0b1111 <= 7
}

/// Returns `true` if `magic`, the first bytes of a stream, may be the start of the magic bytes of a supported format
/// that are longer than it, so that the format cannot be detected without reading more bytes.
///
/// Otherwise, reading more bytes does not change the detected format, so a stream that has no more bytes yet does not
/// need to be waited for.
pub(crate) fn needs_more_magic(magic: &[u8]) -> bool {
    if magic.len() >= MAX_MAGIC_BYTES {
        return false;
    }
    #[cfg(feature = "flate2")]
    if let [cmf] = magic {
        if is_zlib_cmf(*cmf) {
            return true;
        }
    }
    MAGICS
        .iter()
        .any(|m| m.len() > magic.len() && m.starts_with(magic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_needs_more_magic() {
        for magic in MAGICS {
            for len in 0..magic.len() {
                assert!(needs_more_magic(&magic[..len]), "{:?}", &magic[..len]);
            }
            assert!(!needs_more_magic(magic), "{:?}", magic);
        }
        for magic in [&b"o"[..], b"ok", b"ok\n", b"{\"a\"", b"hello!"] {
            assert!(!needs_more_magic(magic), "{:?}", magic);
        }
        #[cfg(feature = "flate2")]
        {
            assert!(needs_more_magic(&[0x78]));
            assert!(!needs_more_magic(&[0x78, 0x9c]));
        }
    }
}
