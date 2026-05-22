use core::fmt;
use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum ErrorMiniKV {
    /// Error para cuando una clave no se encuentra.
    NotFound,
    /// Error para cuando la cantidad de argumentos es superior a la necesaria.
    ExtraArgument,
    /// Error en creacion, apertura, lectura o escritura en .minikv.data
    InvalidDataFile,
    /// Error en creacion, apertura, lectura o escritura en .minikv.log
    InvalidLogFile,
    /// Error para cuando la cantidad de argumentos es menor a la necesaria.
    MissingArgument,
    /// Error para cuando el comando no es ni set, get, length o snapshot.
    UnknownCommand,
}

impl Display for ErrorMiniKV {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let err_type = match self {
            ErrorMiniKV::NotFound => "NOT FOUND",
            ErrorMiniKV::ExtraArgument => "EXTRA ARGUMENT",
            ErrorMiniKV::InvalidDataFile => "INVALID DATA FILE",
            ErrorMiniKV::InvalidLogFile => "INVALID LOG FILE",
            ErrorMiniKV::MissingArgument => "MISSING ARGUMENT",
            ErrorMiniKV::UnknownCommand => "UNKNOWN COMMAND",
        };
        write!(f, "ERROR \"{}\"", err_type)
    }
}

impl std::error::Error for ErrorMiniKV {}
