use std::fmt;
use std::io;

#[derive(Debug)]
pub enum B32Error {
    Io(io::Error),
    InvalidSymbol { byte: u8, index: usize },
    InvalidPadding { index: usize },
    InvalidLength { length: usize },
    NonZeroTrailingBits { bits: u32 },
}

impl fmt::Display for B32Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            B32Error::Io(error) => write!(formatter, "i/o error: {error}"),
            B32Error::InvalidSymbol { byte, index } => {
                write!(formatter, "invalid symbol 0x{byte:02x} at byte {index}")
            }
            B32Error::InvalidPadding { index } => {
                write!(formatter, "invalid padding at byte {index}")
            }
            B32Error::InvalidLength { length } => {
                write!(formatter, "invalid base32 length: {length} symbols")
            }
            B32Error::NonZeroTrailingBits { bits } => {
                write!(formatter, "non-zero trailing bits: {bits}")
            }
        }
    }
}

impl std::error::Error for B32Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            B32Error::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for B32Error {
    fn from(error: io::Error) -> Self {
        B32Error::Io(error)
    }
}
