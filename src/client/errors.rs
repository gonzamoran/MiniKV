use core::fmt;
use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum ErrorClient {
    NotFound,
    ExtraArgument,
    MissingArgument,
    UnknownCommand,
}

impl Display for ErrorClient {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let err_type = match self {
            ErrorClient::NotFound => "NOT FOUND",
            ErrorClient::ExtraArgument => "EXTRA ARGUMENT",
            ErrorClient::MissingArgument => "MISSING ARGUMENT",
            ErrorClient::UnknownCommand => "UNKNOWN COMMAND",
        };
        write!(f, "ERROR \"{}\"", err_type)
    }
}
impl std::error::Error for ErrorClient {}

#[derive(Debug, PartialEq)]
pub enum ErrorComunicacion {
    Timeout,
    ConnectionClosed,
    ClientSocketBinding,
}
impl fmt::Display for ErrorComunicacion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let err_type = match self {
            ErrorComunicacion::Timeout => "TIMEOUT",
            ErrorComunicacion::ConnectionClosed => "CONNECTION CLOSED",
            ErrorComunicacion::ClientSocketBinding => "CLIENT SOCKET BINDING",
        };
        write!(f, "ERROR \"{}\"", err_type)
    }
}
impl std::error::Error for ErrorComunicacion {}
