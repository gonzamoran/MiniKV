use std::env::args;
use std::io::stdin;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use minikv::client::errors::ErrorComunicacion;

/// Valida los argumentos recibidos de la linea de comandos e intenta establecer la coneccion con el servidor de la MiniKV.
///
/// El formato del puerto que se espera como argumento debe ser igual al que se usa en el servidor.
///
/// Puede devolver ClientSockentBinding si falla al momento de conectarlo.
fn main() -> Result<(), ErrorComunicacion> {
    let argv = args().collect::<Vec<String>>();

    if argv.len() != 2 {
        return Err(ErrorComunicacion::ClientSocketBinding);
    }

    let address = argv.get(1).ok_or(ErrorComunicacion::ClientSocketBinding)?;

    client_run(address, &mut stdin())
}

/// Lee los comandos del cliente por stdin, envia al servidor y espera una respuesta. (Se espera respuesta por comando).
///
/// Se establecio un tiempo de 5 segundos de timeout para lectura, si el servidor no puede responder en ese tiempo, se devolvera un Timeout.
///
/// En el caso similar al de escribir_respuesta, se usa flush para garantizarme de que los datos se envian de forma inmediata.
///
/// Puede devolver 3 errores:
/// Timeout, como mencionamos, si el servidor no responde dentro del tiempo de 5 segundos.
/// ConnectionClosed su la conexion se cierra u ocurre algun error.
/// ClientSocketBinding si falla al conectar al cliente con el servidor.
///
fn client_run(addres: &str, stream: &mut dyn Read) -> Result<(), ErrorComunicacion> {
    let socket = TcpStream::connect(addres).map_err(|_| ErrorComunicacion::ClientSocketBinding)?;
    socket
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|_| ErrorComunicacion::ConnectionClosed)?;

    let reader_stdin = BufReader::new(stream);
    let mut reader_socket = BufReader::new(&socket);

    for linea in reader_stdin.lines() {
        let linea = linea.map_err(|_| ErrorComunicacion::ConnectionClosed)?;
        (&socket)
            .write_all(format!("{}\n", linea).as_bytes())
            .map_err(|_| ErrorComunicacion::ConnectionClosed)?;
        (&socket)
            .flush()
            .map_err(|_| ErrorComunicacion::ConnectionClosed)?;
        let mut respuesta = String::new();
        match reader_socket.read_line(&mut respuesta) {
            Ok(0) => return Err(ErrorComunicacion::ConnectionClosed),
            Ok(_) => print!("{}", respuesta),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                return Err(ErrorComunicacion::Timeout);
            }
            Err(_) => return Err(ErrorComunicacion::ConnectionClosed),
        }
    }
    Ok(())
}
