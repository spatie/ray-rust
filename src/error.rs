/// A serialization, configuration, transport or execution-control failure.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A value could not be serialized or JSON could not be decoded.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// The Ray server could not be reached, or returned an HTTP error.
    #[error(transparent)]
    Transport(#[from] ureq::Error),
    /// A local file could not be read.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// XML could not be parsed or formatted.
    #[error("invalid XML: {0}")]
    Xml(#[from] XmlError),
    /// An environment variable has an invalid value.
    #[error("invalid Ray configuration: {0}")]
    Config(#[from] ConfigError),
    /// A table value was neither an array nor an object.
    #[error("table expects an array or object")]
    InvalidTable,
    /// Another thread panicked while modifying this client's state.
    #[error("Ray client state is poisoned")]
    StatePoisoned,
    /// The Stop execution button was pressed in Ray.
    #[error("stop execution requested in Ray")]
    StopExecutionRequested,
}

/// An invalid environment setting, identified without exposing its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// `RAY_PORT` is not an integer between 1 and 65535.
    #[error("RAY_PORT must be between 1 and 65535")]
    InvalidPort,
    /// The named variable is not `true`, `false`, `1` or `0`.
    #[error("{variable} must be true or false")]
    InvalidBoolean {
        /// The environment variable's name.
        variable: &'static str,
    },
    /// The named variable contains non-Unicode data.
    #[error("{variable} must be Unicode")]
    NonUnicode {
        /// The environment variable's name.
        variable: &'static str,
    },
}

/// The cause of an XML parsing or formatting failure.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum XmlError {
    /// The input is not a well-formed XML document.
    #[error(transparent)]
    Parse(#[from] roxmltree::Error),
    /// Reading XML events failed.
    #[error(transparent)]
    Read(#[from] quick_xml::Error),
    /// Writing formatted XML failed.
    #[error(transparent)]
    Write(#[from] std::io::Error),
    /// Formatted XML was not UTF-8.
    #[error(transparent)]
    Encoding(#[from] std::string::FromUtf8Error),
}
