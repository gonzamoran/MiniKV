use core::fmt;
use std::fmt::{Display, Formatter};

// use crate::errores::ErrorMiniKV;

#[derive(Debug, PartialEq)]

pub enum ErrorServer {
    /// No se reciben los argumentos esperados en la ejecucion del server.
    InvalidArgs,
    /// El servidor no puede bindear un socket en la direccion especificada.
    ServerSocketBinding,
    InvalidDataFile,
    InvalidLogFile,
}

impl Display for ErrorServer {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let err_type = match self {
            ErrorServer::InvalidArgs => "INVALID ARGS",
            ErrorServer::ServerSocketBinding => "SERVER SOCKET BINDING",
            ErrorServer::InvalidDataFile => "INVALID DATA FILE",
            ErrorServer::InvalidLogFile => "INVALID LOG FILE",
        };
        write!(f, "ERROR \"{}\"", err_type)
    }
}
impl std::error::Error for ErrorServer {}
