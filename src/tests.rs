macro_rules! define_decoder_tests {
    () => {
        #[cfg(test)]
        mod tests {
            use std::collections::VecDeque;
            use std::io::Write;

            use arbitrary::Unstructured;
            use arbtest::arbtest;

            use super::*;
            use crate::test::test_read_trait;
            use crate::test::Finish;
            use crate::test::NBytesReader;

            #[cfg(feature = "flate2")]
            #[test]
            fn write_gz_read_any() {
                use flate2::write::GzEncoder;
                use flate2::Compression;
                arbtest(|u| {
                    let compression = Compression::new(u.int_in_range(0..=9)?);
                    let writer = GzEncoder::new(Vec::new(), compression);
                    write_some_read_any(writer, u)
                });
            }

            #[cfg(feature = "bzip2")]
            #[test]
            fn write_bz_read_any() {
                use bzip2::write::BzEncoder;
                use bzip2::Compression;
                arbtest(|u| {
                    let compression = Compression::new(u.int_in_range(1..=9)?);
                    let writer = BzEncoder::new(Vec::new(), compression);
                    write_some_read_any(writer, u)
                });
            }

            #[cfg(feature = "flate2")]
            #[test]
            fn write_zlib_read_any() {
                use flate2::write::ZlibEncoder;
                use flate2::Compression;
                arbtest(|u| {
                    let compression = Compression::new(u.int_in_range(1..=9)?);
                    let writer = ZlibEncoder::new(Vec::new(), compression);
                    write_some_read_any(writer, u)
                });
            }

            #[cfg(feature = "xz")]
            #[test]
            fn write_xz_read_any() {
                use xz::write::XzEncoder;
                arbtest(|u| {
                    let compression = u.int_in_range(0..=9)?;
                    let writer = XzEncoder::new(Vec::new(), compression);
                    write_some_read_any(writer, u)
                });
            }

            #[cfg(feature = "zstd")]
            #[test]
            fn write_zstd_read_any() {
                use zstd::stream::write::Encoder;
                arbtest(|u| {
                    let compression = u.int_in_range(0..=22)?;
                    let writer = Encoder::new(Vec::new(), compression).unwrap();
                    write_some_read_any(writer, u)
                });
            }

            #[test]
            fn test_any_decoder() {
                #[cfg(feature = "flate2")]
                test_read_trait(new_gz_reader);
                #[cfg(feature = "flate2")]
                test_read_trait(new_zlib_reader);
                #[cfg(feature = "bzip2")]
                test_read_trait(new_bz_reader);
                #[cfg(feature = "xz")]
                test_read_trait(new_xz_reader);
                #[cfg(feature = "zstd")]
                test_read_trait(new_zstd_reader);
            }

            #[cfg(feature = "flate2")]
            fn new_gz_reader(
                vec: VecDeque<u8>,
                u: &mut Unstructured,
            ) -> AnyDecoder<NBytesReader<VecDeque<u8>>> {
                use flate2::write::GzEncoder;
                use flate2::Compression;
                let compression = Compression::new(u.int_in_range(0..=9).unwrap());
                let mut writer = GzEncoder::new(Vec::new(), compression);
                let bytes = vec.into_iter().collect::<Vec<_>>();
                writer.write_all(&bytes).unwrap();
                let compressed: VecDeque<u8> = writer.finish().unwrap().into();
                let reader = NBytesReader::new(compressed, u.int_in_range(1..=100).unwrap());
                AnyDecoder::new(reader)
            }

            #[cfg(feature = "flate2")]
            fn new_zlib_reader(
                vec: VecDeque<u8>,
                u: &mut Unstructured,
            ) -> AnyDecoder<NBytesReader<VecDeque<u8>>> {
                use flate2::write::ZlibEncoder;
                use flate2::Compression;
                let compression = Compression::new(u.int_in_range(0..=9).unwrap());
                let mut writer = ZlibEncoder::new(Vec::new(), compression);
                let bytes = vec.into_iter().collect::<Vec<_>>();
                writer.write_all(&bytes).unwrap();
                let compressed: VecDeque<u8> = writer.finish().unwrap().into();
                let reader = NBytesReader::new(compressed, u.int_in_range(1..=100).unwrap());
                AnyDecoder::new(reader)
            }

            #[cfg(feature = "bzip2")]
            fn new_bz_reader(
                vec: VecDeque<u8>,
                u: &mut Unstructured,
            ) -> AnyDecoder<NBytesReader<VecDeque<u8>>> {
                use bzip2::write::BzEncoder;
                use bzip2::Compression;
                let compression = Compression::new(u.int_in_range(1..=9).unwrap());
                let mut writer = BzEncoder::new(Vec::new(), compression);
                let bytes = vec.into_iter().collect::<Vec<_>>();
                writer.write_all(&bytes).unwrap();
                let compressed: VecDeque<u8> = writer.finish().unwrap().into();
                let reader = NBytesReader::new(compressed, u.int_in_range(1..=100).unwrap());
                AnyDecoder::new(reader)
            }

            #[cfg(feature = "xz")]
            fn new_xz_reader(
                vec: VecDeque<u8>,
                u: &mut Unstructured,
            ) -> AnyDecoder<NBytesReader<VecDeque<u8>>> {
                use xz::write::XzEncoder;
                let compression = u.int_in_range(0..=9).unwrap();
                let mut writer = XzEncoder::new(Vec::new(), compression);
                let bytes = vec.into_iter().collect::<Vec<_>>();
                writer.write_all(&bytes).unwrap();
                let compressed: VecDeque<u8> = writer.finish().unwrap().into();
                let reader = NBytesReader::new(compressed, u.int_in_range(1..=100).unwrap());
                AnyDecoder::new(reader)
            }

            #[cfg(feature = "zstd")]
            fn new_zstd_reader(
                vec: VecDeque<u8>,
                u: &mut Unstructured,
            ) -> AnyDecoder<NBytesReader<VecDeque<u8>>> {
                use zstd::stream::write::Encoder;
                let compression = u.int_in_range(0..=22).unwrap();
                let mut writer = Encoder::new(Vec::new(), compression).unwrap();
                let bytes = vec.into_iter().collect::<Vec<_>>();
                writer.write_all(&bytes).unwrap();
                let compressed: VecDeque<u8> = writer.finish().unwrap().into();
                let reader = NBytesReader::new(compressed, u.int_in_range(1..=100).unwrap());
                AnyDecoder::new(reader)
            }

            #[test]
            fn does_not_wait_for_more_bytes_when_they_cannot_change_the_format() {
                let cases: [&[&[u8]]; 6] = [
                    &[b"o"],
                    &[b"ok\n"],
                    &[b"hello"],
                    // the first chunks may be the start of a format, which the next one rules out
                    &[b"B", b"\n"],
                    &[b"\x1f", b"x\n"],
                    &[b"x", b"\n"],
                ];
                for chunks in cases {
                    let data = chunks.concat();
                    let mut reader = AnyDecoder::new(std::io::BufReader::new(LiveReader(chunks)));
                    let mut actual = Vec::new();
                    while actual.len() < data.len() {
                        let mut buf = [0_u8; 16];
                        let n = reader.read(&mut buf).unwrap();
                        actual.extend_from_slice(&buf[..n]);
                    }
                    assert_eq!(data, actual);
                    assert_eq!(crate::Format::Verbatim, reader.kind().unwrap());
                }
            }

            #[cfg(feature = "nightly")]
            #[test]
            fn read_buf_does_not_wait_for_more_bytes_after_the_magic_bytes() {
                let mut reader =
                    AnyDecoder::new(std::io::BufReader::new(LiveReader(&[b"B", b"\n"])));
                let mut storage = [std::mem::MaybeUninit::<u8>::uninit(); 16];
                let mut buf = std::io::BorrowedBuf::from(&mut storage[..]);
                reader.read_buf(buf.unfilled()).unwrap();
                assert_eq!(b"B\n", buf.filled());
            }

            /// A stream that has the chunks of `self.0`, one per read, and no more bytes yet, as a pipe whose writer
            /// keeps it open.
            struct LiveReader(&'static [&'static [u8]]);

            impl std::io::Read for LiveReader {
                fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                    let Some((chunk, rest)) = self.0.split_first() else {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::WouldBlock,
                            "no more bytes yet",
                        ));
                    };
                    // the chunks are shorter than any buffer they are read into
                    buf[..chunk.len()].copy_from_slice(chunk);
                    self.0 = rest;
                    Ok(chunk.len())
                }
            }

            fn write_some_read_any<W: Write + Finish<Vec<u8>>>(
                mut writer: W,
                u: &mut Unstructured,
            ) -> arbitrary::Result<()> {
                let expected: Vec<u8> = u.arbitrary()?;
                writer.write_all(&expected).unwrap();
                let compressed = writer.finish().unwrap();
                let capacity = u.int_in_range(1..=4096)?;
                let reader = NBytesReader::new(&compressed[..], capacity);
                //eprintln!("compressed {:#x?}", compressed);
                let mut reader = AnyDecoder::new(reader);
                let mut actual = Vec::new();
                reader.read_to_end(&mut actual).unwrap();
                assert_eq!(expected, actual);
                Ok(())
            }
        }
    };
}

pub(crate) use define_decoder_tests;
