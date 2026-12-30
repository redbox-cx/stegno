//! The error type of Stegno.
//!
//! Every function in stegno-core that can fail returns `Result<T>`. The GUI
//! shows the error as readable text (`error.to_string()`), so the program never
//! crashes because of a bad file or a wrong password.

use std::fmt;

/// Everything that can go wrong in Stegno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StegnoError {
    /// The image file could not be read. Contains the technical reason.
    ImageLoad(String),
    /// The image file could not be written. Contains the technical reason.
    ImageSave(String),
    /// The image has too few colour values to hold even the header.
    ImageTooSmall,
    /// The content does not fit into the image. Both sizes are in bytes.
    TooLarge { needed: usize, available: usize },
    /// The image does not start with the Stegno marker.
    NoHiddenData,
    /// The data was written by a different version of the format.
    UnsupportedVersion(u8),
    /// The content is encrypted, but no password was given.
    PasswordRequired,
    /// Decryption failed. AES-GCM cannot tell the two causes apart.
    WrongPasswordOrDamaged,
    /// The hidden data contradicts itself or does not fit into the image.
    Damaged,
    /// The strength is not between 1 and 4 bits per colour value.
    InvalidStrength(u8),
    /// Two images that should be compared have different sizes, or are empty.
    SizeMismatch,
    /// Encryption or random numbers failed. Must never contain the password.
    Crypto(String),
}

/// Short form for results of stegno-core.
pub type Result<T> = std::result::Result<T, StegnoError>;

// `Display` decides which text the user sees. Every message also says what the
// user can do about the problem.
impl fmt::Display for StegnoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ImageLoad(reason) => write!(
                f,
                "Could not open the image: {reason}. Try another PNG, BMP or JPEG file."
            ),
            Self::ImageSave(reason) => write!(
                f,
                "Could not save the image: {reason}. Try another folder or file name."
            ),
            Self::ImageTooSmall => {
                write!(f, "This image is too small. Choose a larger image.")
            }
            Self::TooLarge { needed, available } => write!(
                f,
                "The content needs {needed} bytes, but only {available} bytes fit. \
                 Choose a larger image, a higher strength or less content."
            ),
            Self::NoHiddenData => write!(
                f,
                "No hidden data found. Check that this is the original PNG saved by Stegno."
            ),
            Self::UnsupportedVersion(version) => write!(
                f,
                "This image uses format version {version}, which this app cannot read. \
                 Open it with a matching version of Stegno."
            ),
            Self::PasswordRequired => {
                write!(f, "The content is encrypted. Enter the password.")
            }
            Self::WrongPasswordOrDamaged => write!(
                f,
                "Wrong password, or the image was changed. \
                 Check the password and use the original PNG."
            ),
            Self::Damaged => write!(
                f,
                "The hidden data is damaged. Use the original PNG, \
                 not a copy that was edited or sent through a messenger."
            ),
            Self::InvalidStrength(bits) => write!(
                f,
                "Strength {bits} is not possible. Choose a value from 1 to 4."
            ),
            Self::SizeMismatch => write!(
                f,
                "The images cannot be compared. Choose two images with the same width and height."
            ),
            Self::Crypto(reason) => {
                write!(f, "Encryption or decryption failed: {reason}. Try again.")
            }
        }
    }
}

// Marks StegnoError as a normal Rust error type.
impl std::error::Error for StegnoError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_contain_the_details() {
        let too_large = StegnoError::TooLarge {
            needed: 500,
            available: 120,
        };
        assert_eq!(
            too_large.to_string(),
            "The content needs 500 bytes, but only 120 bytes fit. \
             Choose a larger image, a higher strength or less content."
        );
        assert_eq!(
            StegnoError::ImageLoad("file not found".into()).to_string(),
            "Could not open the image: file not found. Try another PNG, BMP or JPEG file."
        );
        assert_eq!(
            StegnoError::InvalidStrength(7).to_string(),
            "Strength 7 is not possible. Choose a value from 1 to 4."
        );
    }
}
