macro_rules! import_decoders {
    (Read) => {
        #[cfg(feature = "sirocco")]
        use crate::sirocco_decoder::read::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "bzip2")]
        use bzip2::read::BzDecoder;
        #[cfg(all(feature = "flate2", not(feature = "sirocco")))]
        use flate2::read::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "xz")]
        use xz::read::XzDecoder;
        // TODO ???
        #[cfg(feature = "zstd")]
        use zstd::stream::read::Decoder as ZstdDecoder;
    };
    (BufRead) => {
        #[cfg(feature = "sirocco")]
        use crate::sirocco_decoder::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "bzip2")]
        use bzip2::bufread::BzDecoder;
        #[cfg(all(feature = "flate2", not(feature = "sirocco")))]
        use flate2::bufread::{MultiGzDecoder, ZlibDecoder};
        #[cfg(feature = "xz")]
        use xz::bufread::XzDecoder;
        #[cfg(feature = "zstd")]
        use zstd::stream::read::Decoder as ZstdDecoder;
    };
}

pub(crate) use import_decoders;

macro_rules! define_inner_decoder {
    ($trait: ident) => {
        crate::import_decoders!($trait);

        enum InnerDecoder<R: $trait> {
            Empty(Empty),
            Reader(R),
            #[cfg(feature = "flate2")]
            Gz(MultiGzDecoder<R>),
            #[cfg(feature = "bzip2")]
            Bz(BzDecoder<R>),
            #[cfg(feature = "flate2")]
            Zlib(ZlibDecoder<R>),
            #[cfg(feature = "xz")]
            Xz(XzDecoder<R>),
            #[cfg(feature = "zstd")]
            Zstd(crate::zstd_decoder!($trait, R)),
        }

        impl<R: $trait> InnerDecoder<MagicReader<R>> {
            fn new(
                mut reader: MagicReader<R>,
                fail_on_unknown_format: bool,
            ) -> Result<Self, Error> {
                let magic = reader.read_magic()?;
                let magic = if crate::needs_more_magic(magic) {
                    reader.read_magic_slow()?
                } else {
                    magic
                };
                match magic {
                    #[cfg(feature = "xz")]
                    magic if magic.starts_with(crate::XZ_MAGIC) => {
                        Ok(InnerDecoder::Xz(XzDecoder::new_multi_decoder(reader)))
                    }
                    #[cfg(feature = "zstd")]
                    magic if magic.starts_with(crate::ZSTD_MAGIC) => Ok(InnerDecoder::Zstd(
                        crate::zstd_decoder_new!($trait, reader)?,
                    )),
                    #[cfg(feature = "flate2")]
                    magic if magic.starts_with(crate::GZ_MAGIC) => {
                        Ok(InnerDecoder::Gz(MultiGzDecoder::new(reader)))
                    }
                    #[cfg(feature = "bzip2")]
                    magic if magic.starts_with(crate::BZ_MAGIC) => {
                        Ok(InnerDecoder::Bz(BzDecoder::new(reader)))
                    }
                    #[cfg(feature = "flate2")]
                    [cmf, flg, ..] if crate::is_zlib_header(*cmf, *flg) => {
                        Ok(InnerDecoder::Zlib(ZlibDecoder::new(reader)))
                    }
                    // TODO pbzx
                    _ if fail_on_unknown_format => Err(Error::new(
                        ErrorKind::InvalidData,
                        "unknown compression format",
                    )),
                    _ => Ok(InnerDecoder::Reader(reader)),
                }
            }
        }
    };
}

pub(crate) use define_inner_decoder;

macro_rules! zstd_decoder_new {
    (BufRead, $reader: ident) => {
        ZstdDecoder::with_buffer($reader)
    };
    (Read, $reader: ident) => {
        ZstdDecoder::new($reader)
    };
}

pub(crate) use zstd_decoder_new;

macro_rules! zstd_decoder {
    (BufRead, $r: ident) => {
        ZstdDecoder<'static, $r>
    };
    (Read, $r: ident) => {
        ZstdDecoder<'static, std::io::BufReader<$r>>
    };
}

pub(crate) use zstd_decoder;

macro_rules! zstd_get_ref {
    (BufRead, $r: ident) => {
        $r.get_ref().get_ref()
    };
    (Read, $r: ident) => {
        $r.get_ref().get_ref().get_ref()
    };
}

pub(crate) use zstd_get_ref;

macro_rules! zstd_get_mut {
    (BufRead, $r: ident) => {
        $r.get_mut().get_mut()
    };
    (Read, $r: ident) => {
        $r.get_mut().get_mut().get_mut()
    };
}

pub(crate) use zstd_get_mut;

macro_rules! zstd_into_inner {
    (BufRead, $r: ident) => {
        $r.finish().into_inner()
    };
    (Read, $r: ident) => {
        $r.finish().into_inner().into_inner()
    };
}

pub(crate) use zstd_into_inner;

#[cfg(feature = "sirocco")]
pub(crate) mod sirocco_decoder {
    use std::io::BufRead;
    use std::io::BufReader;
    use std::io::Error;
    use std::io::Read;
    use std::ops::Range;

    use sirocco::inflate::Decoder;
    use sirocco::Format;

    const BUF_LEN: usize = 256 * 1024;

    /// Multi-member gzip (`GZIP = true`) or zlib decoder.
    pub(crate) struct SiroccoDecoder<R, const GZIP: bool> {
        reader: R,
        decoder: Box<Decoder>,
        buf: Vec<u8>,
        pending: Range<usize>,
        full: bool,
        done: bool,
    }

    pub(crate) type MultiGzDecoder<R> = SiroccoDecoder<R, true>;
    pub(crate) type ZlibDecoder<R> = SiroccoDecoder<R, false>;

    impl<R: BufRead, const GZIP: bool> SiroccoDecoder<R, GZIP> {
        pub(crate) fn new(reader: R) -> Self {
            let format = if GZIP { Format::Gzip } else { Format::Zlib };
            Self {
                reader,
                decoder: Box::new(Decoder::new(format)),
                buf: Vec::new(),
                pending: 0..0,
                full: false,
                done: false,
            }
        }

        pub(crate) fn get_ref(&self) -> &R {
            &self.reader
        }

        pub(crate) fn get_mut(&mut self) -> &mut R {
            &mut self.reader
        }

        pub(crate) fn into_inner(self) -> R {
            self.reader
        }

        /// Decodes until there is pending output or the input ends.
        fn fill(&mut self) -> Result<(), Error> {
            if self.buf.is_empty() {
                self.buf = vec![0; BUF_LEN];
            }
            while self.pending.is_empty() {
                // The decoder writes after the history it keeps in `buf`.
                let mut pos = self.pending.end;
                if self.done {
                    if !GZIP {
                        return Ok(());
                    }
                    // Next gzip member, decoded from the start of `buf`.
                    pos = 0;
                } else if self.full {
                    pos -= self.decoder.make_room(&mut self.buf);
                }
                let input = self.reader.fill_buf()?;
                let eof = input.is_empty();
                if self.done && eof {
                    return Ok(());
                }
                let progress = self.decoder.decompress(input, &mut self.buf, eof)?;
                self.pending = pos..pos + progress.output.len();
                (self.done, self.full) = (progress.done, progress.full);
                self.reader.consume(progress.consumed);
            }
            Ok(())
        }
    }

    impl<R: BufRead, const GZIP: bool> Read for SiroccoDecoder<R, GZIP> {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
            if buf.is_empty() {
                return Ok(0);
            }
            self.fill()?;
            let n = self.pending.len().min(buf.len());
            let start = self.pending.start;
            buf[..n].copy_from_slice(&self.buf[start..start + n]);
            self.pending.start += n;
            Ok(n)
        }
    }

    pub(crate) mod read {
        use super::*;

        /// [`SiroccoDecoder`](super::SiroccoDecoder) over a buffered [`Read`].
        pub(crate) struct SiroccoDecoder<R, const GZIP: bool>(
            super::SiroccoDecoder<BufReader<R>, GZIP>,
        );

        pub(crate) type MultiGzDecoder<R> = SiroccoDecoder<R, true>;
        pub(crate) type ZlibDecoder<R> = SiroccoDecoder<R, false>;

        impl<R: Read, const GZIP: bool> SiroccoDecoder<R, GZIP> {
            pub(crate) fn new(reader: R) -> Self {
                Self(super::SiroccoDecoder::new(BufReader::new(reader)))
            }

            pub(crate) fn get_ref(&self) -> &R {
                self.0.get_ref().get_ref()
            }

            pub(crate) fn get_mut(&mut self) -> &mut R {
                self.0.get_mut().get_mut()
            }

            pub(crate) fn into_inner(self) -> R {
                self.0.into_inner().into_inner()
            }
        }

        impl<R: Read, const GZIP: bool> Read for SiroccoDecoder<R, GZIP> {
            fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
                self.0.read(buf)
            }
        }
    }
}
