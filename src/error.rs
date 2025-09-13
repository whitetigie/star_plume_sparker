use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Io(std::io::Error),
    Json(serde_json::Error),
    Yaml(serde_yaml::Error),
    Gemini(String),
    UserInput(String),
    Png(png::EncodingError),
    PngDecode(png::DecodingError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Io(err) => write!(f, "IO Error: {}", err),
            AppError::Json(err) => write!(f, "JSON Parsing Error: {}", err),
            AppError::Yaml(err) => write!(f, "YAML Serialization Error: {}", err),
            AppError::Gemini(err) => write!(f, "Gemini CLI Error: {}", err),
            AppError::UserInput(err) => write!(f, "User Input Error: {}", err),
            AppError::Png(err) => write!(f, "PNG Encoding Error: {}", err),
            AppError::PngDecode(err) => write!(f, "PNG Decoding Error: {}", err),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Io(err)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Json(err)
    }
}

impl From<serde_yaml::Error> for AppError {
    fn from(err: serde_yaml::Error) -> Self {
        AppError::Yaml(err)
    }
}

impl From<png::EncodingError> for AppError {
    fn from(err: png::EncodingError) -> Self {
        AppError::Png(err)
    }
}

impl From<png::DecodingError> for AppError {
    fn from(err: png::DecodingError) -> Self {
        AppError::PngDecode(err)
    }
}
