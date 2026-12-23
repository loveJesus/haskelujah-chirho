// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! How the interface file's bytes become values and back. Numbers are written seven bits
//! a byte, the lowest first; a constructor as its number and then its fields; a list as
//! its length and then its items. `StreamChirho.hs` is the writer.
//! workflow: next-pipeline-chirho/sources-chirho/library-interfaces-chirho

use std::fmt;

/// The interface file does not hold what the reader expects at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceErrorChirho {
    /// What was being read.
    pub reading_chirho: &'static str,
    /// The byte it was read at, from the start of the part being read.
    pub at_chirho: usize,
}

impl fmt::Display for InterfaceErrorChirho {
    fn fmt(&self, formatter_chirho: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter_chirho,
            "the library interface file is damaged: no {} at byte {}",
            self.reading_chirho, self.at_chirho
        )
    }
}

impl std::error::Error for InterfaceErrorChirho {}

/// A position in the file's bytes.
pub(super) struct ReaderChirho<'a> {
    bytes_chirho: &'a [u8],
    at_chirho: usize,
}

impl<'a> ReaderChirho<'a> {
    pub(super) fn new_chirho(bytes_chirho: &'a [u8]) -> Self {
        Self {
            bytes_chirho,
            at_chirho: 0,
        }
    }

    pub(super) fn at_chirho(&self) -> usize {
        self.at_chirho
    }

    pub(super) fn error_chirho(&self, reading_chirho: &'static str) -> InterfaceErrorChirho {
        InterfaceErrorChirho {
            reading_chirho,
            at_chirho: self.at_chirho,
        }
    }

    pub(super) fn take_chirho(
        &mut self,
        length_chirho: usize,
        reading_chirho: &'static str,
    ) -> Result<&'a [u8], InterfaceErrorChirho> {
        let taken_chirho = self
            .bytes_chirho
            .get(self.at_chirho..)
            .and_then(|rest_chirho| rest_chirho.get(..length_chirho))
            .ok_or_else(|| self.error_chirho(reading_chirho))?;
        self.at_chirho += length_chirho;
        Ok(taken_chirho)
    }

    pub(super) fn number_chirho(&mut self) -> Result<u32, InterfaceErrorChirho> {
        let mut value_chirho = 0_u64;
        for shift_chirho in (0..35).step_by(7) {
            let byte_chirho = self.take_chirho(1, "number")?[0];
            value_chirho |= u64::from(byte_chirho & 127) << shift_chirho;
            if byte_chirho < 128 {
                return u32::try_from(value_chirho).map_err(|_| self.error_chirho("32-bit number"));
            }
        }
        Err(self.error_chirho("32-bit number"))
    }

    pub(super) fn length_chirho(&mut self) -> Result<usize, InterfaceErrorChirho> {
        Ok(self.number_chirho()? as usize)
    }

    /// Everything was read.
    pub(super) fn end_chirho(&self) -> Result<(), InterfaceErrorChirho> {
        if self.at_chirho == self.bytes_chirho.len() {
            Ok(())
        } else {
            Err(self.error_chirho("end"))
        }
    }
}

#[cfg(test)]
pub(super) fn write_number_chirho(mut value_chirho: u32, out_chirho: &mut Vec<u8>) {
    while value_chirho >= 128 {
        out_chirho.push((value_chirho & 127) as u8 | 128);
        value_chirho >>= 7;
    }
    out_chirho.push(value_chirho as u8);
}

/// Lengths in the file fit in 32 bits: the whole file does.
#[cfg(test)]
pub(super) fn write_length_chirho(length_chirho: usize, out_chirho: &mut Vec<u8>) {
    let length_chirho = u32::try_from(length_chirho).expect("a length in a file of a few MB");
    write_number_chirho(length_chirho, out_chirho);
}

/// A value the interface file holds. Only the tests write: the compiler reads.
pub(super) trait CodecChirho: Sized {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho>;
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>);
}

impl CodecChirho for u32 {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        reader_chirho.number_chirho()
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        write_number_chirho(*self, out_chirho);
    }
}

impl CodecChirho for bool {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        match reader_chirho.number_chirho()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(reader_chirho.error_chirho("bool")),
        }
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        write_number_chirho(u32::from(*self), out_chirho);
    }
}

impl CodecChirho for char {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        let value_chirho = reader_chirho.number_chirho()?;
        Self::from_u32(value_chirho).ok_or_else(|| reader_chirho.error_chirho("character"))
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        write_number_chirho(u32::from(*self), out_chirho);
    }
}

impl<T: CodecChirho> CodecChirho for Box<T> {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        T::read_chirho(reader_chirho).map(Self::new)
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        T::write_chirho(self, out_chirho);
    }
}

impl<T: CodecChirho> CodecChirho for Vec<T> {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        let length_chirho = reader_chirho.length_chirho()?;
        (0..length_chirho)
            .map(|_| T::read_chirho(reader_chirho))
            .collect()
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        write_length_chirho(self.len(), out_chirho);
        for item_chirho in self {
            item_chirho.write_chirho(out_chirho);
        }
    }
}

impl<T: CodecChirho> CodecChirho for Option<T> {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        if bool::read_chirho(reader_chirho)? {
            T::read_chirho(reader_chirho).map(Some)
        } else {
            Ok(None)
        }
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        self.is_some().write_chirho(out_chirho);
        if let Some(value_chirho) = self {
            value_chirho.write_chirho(out_chirho);
        }
    }
}

impl<A: CodecChirho, B: CodecChirho> CodecChirho for (A, B) {
    fn read_chirho(reader_chirho: &mut ReaderChirho<'_>) -> Result<Self, InterfaceErrorChirho> {
        Ok((
            A::read_chirho(reader_chirho)?,
            B::read_chirho(reader_chirho)?,
        ))
    }
    #[cfg(test)]
    fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
        self.0.write_chirho(out_chirho);
        self.1.write_chirho(out_chirho);
    }
}

/// Declares a struct and reads and writes its fields in the order they stand.
macro_rules! interface_struct_chirho {
    (
        $(#[$meta_chirho:meta])*
        pub struct $name_chirho:ident {
            $( $(#[$field_meta_chirho:meta])* pub $field_chirho:ident : $type_chirho:ty ),* $(,)?
        }
    ) => {
        $(#[$meta_chirho])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub struct $name_chirho {
            $( $(#[$field_meta_chirho])* pub $field_chirho: $type_chirho ),*
        }

        impl $crate::interfaces_chirho::codec_chirho::CodecChirho for $name_chirho {
            fn read_chirho(
                reader_chirho: &mut $crate::interfaces_chirho::codec_chirho::ReaderChirho<'_>,
            ) -> Result<Self, $crate::interfaces_chirho::codec_chirho::InterfaceErrorChirho> {
                Ok(Self {
                    $( $field_chirho:
                        $crate::interfaces_chirho::codec_chirho::CodecChirho::read_chirho(
                            reader_chirho,
                        )? ),*
                })
            }
            #[cfg(test)]
            fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
                $( $crate::interfaces_chirho::codec_chirho::CodecChirho::write_chirho(
                    &self.$field_chirho,
                    out_chirho,
                ); )*
            }
        }
    };
}

/// Declares an enum with the number each constructor has in the file. A constructor with
/// parentheses has positional fields; their names are only for the code here.
macro_rules! interface_enum_chirho {
    (
        $(#[$meta_chirho:meta])*
        pub enum $name_chirho:ident {
            $(
                $(#[$variant_meta_chirho:meta])*
                $tag_chirho:literal => $variant_chirho:ident
                $( ( $( $item_chirho:ident : $item_type_chirho:ty ),* $(,)? ) )?
                $( { $( $(#[$field_meta_chirho:meta])* $field_chirho:ident : $type_chirho:ty ),* $(,)? } )?
            ),* $(,)?
        }
    ) => {
        $(#[$meta_chirho])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub enum $name_chirho {
            $(
                $(#[$variant_meta_chirho])*
                $variant_chirho
                $( ( $( $item_type_chirho ),* ) )?
                $( { $( $(#[$field_meta_chirho])* $field_chirho: $type_chirho ),* } )?
            ),*
        }

        impl $crate::interfaces_chirho::codec_chirho::CodecChirho for $name_chirho {
            fn read_chirho(
                reader_chirho: &mut $crate::interfaces_chirho::codec_chirho::ReaderChirho<'_>,
            ) -> Result<Self, $crate::interfaces_chirho::codec_chirho::InterfaceErrorChirho> {
                match reader_chirho.number_chirho()? {
                    $(
                        $tag_chirho => {
                            $( $( let $item_chirho =
                                $crate::interfaces_chirho::codec_chirho::CodecChirho::read_chirho(
                                    reader_chirho,
                                )?; )* )?
                            $( $( let $field_chirho =
                                $crate::interfaces_chirho::codec_chirho::CodecChirho::read_chirho(
                                    reader_chirho,
                                )?; )* )?
                            Ok(Self::$variant_chirho
                                $( ( $( $item_chirho ),* ) )?
                                $( { $( $field_chirho ),* } )?)
                        }
                    )*
                    _ => Err(reader_chirho.error_chirho(stringify!($name_chirho))),
                }
            }
            #[cfg(test)]
            fn write_chirho(&self, out_chirho: &mut Vec<u8>) {
                match self {
                    $(
                        Self::$variant_chirho
                        $( ( $( $item_chirho ),* ) )?
                        $( { $( $field_chirho ),* } )? => {
                            $crate::interfaces_chirho::codec_chirho::write_number_chirho(
                                $tag_chirho,
                                out_chirho,
                            );
                            $( $( $crate::interfaces_chirho::codec_chirho::CodecChirho::write_chirho(
                                $item_chirho,
                                out_chirho,
                            ); )* )?
                            $( $( $crate::interfaces_chirho::codec_chirho::CodecChirho::write_chirho(
                                $field_chirho,
                                out_chirho,
                            ); )* )?
                        }
                    )*
                }
            }
        }
    };
}

pub(super) use {interface_enum_chirho, interface_struct_chirho};
