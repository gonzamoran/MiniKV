use std::env::args;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

use std::sync::{Arc, Mutex};
use std::thread;

use minikv::client::errors::ErrorComunicacion;
use minikv::comandos::*;
use minikv::errores::ErrorMiniKV;
use minikv::gestor_archivos::parsear_linea;
use minikv::minikv::MiniKV;
use minikv::server::errors::ErrorServer;

fn main() -> Result<(), ErrorServer> {
    let argv = args().collect::<Vec<String>>();

    ejecutar_servidor(argv)
}

/// Inicializa el minikv y ejecuta el servidor.
///
/// Valida los argumentos que recibe de la linea de comandos, construye el minikv y comienza el loop del servidor esperando clientes.
/// La direccion que se recibe es del estilo 127.0.0.1:12345 que sera donde se bindea el servidor.
///
///
/// Devolvera InvalidArgs si la cantidad de argumentos es invalida.
/// InvalidDataFile si ocurre un error en la carga de los datos en construir_minikv().
/// ServerSocketBinding si ocurre algun problema al momento de bindear el servidor.
fn ejecutar_servidor(argv: Vec<String>) -> Result<(), ErrorServer> {
    if argv.len() != 2 {
        return Err(ErrorServer::InvalidArgs);
    }
    let kv = MiniKV::construir_minikv().map_err(|_| ErrorServer::InvalidDataFile)?;
    let kv = Arc::new(Mutex::new(kv));

    let addres = argv.get(1).ok_or(ErrorServer::InvalidArgs)?;
    server_run(addres, kv).map_err(|_| ErrorServer::ServerSocketBinding)
}

/// Inicializa el listenerTCP.
///
/// Por cada conexion de un cliente, se nueva un nuevo hilo que maneja al cliente.
///
/// Se comparte entre threads el MiniKV usando Arc<Mutex>>. Arc (Atomic Reference Counted)
/// Mutex ayuda a que un solo hilo pueda acceder.  Mientras un thread ejecuta un comando, el resto tiene que esperar por el uso de lock.
///
/// Devuelve un error si falla el bind, o si no se acepta la conexion al servidor.
fn server_run(addres: &str, kv: Arc<Mutex<MiniKV>>) -> std::io::Result<()> {
    let listener = TcpListener::bind(addres)?;

    for stream in listener.incoming() {
        let stream = stream?;
        let kv_clone = Arc::clone(&kv);

        thread::spawn(move || {
            if manejar_cliente(stream, kv_clone).is_err() {
                eprintln!("{}", ErrorComunicacion::ConnectionClosed);
            }
        });
    }
    Ok(())
}

/// Maneja la comunicacion con un cliente que esta conectado al servidor.
///
/// Lee os comandos linea a linea desde el socket, lo procesa y luego envia una respuesta por cada uno.
///
/// Cada linea representara a un comando, y cada comango genera una respuesta.
///
/// ErrorConection::ConectionCLosed si el cliente se desconecta o si ocurre un error.
pub fn manejar_cliente(stream: TcpStream, kv: Arc<Mutex<MiniKV>>) -> Result<(), ErrorComunicacion> {
    let lector = BufReader::new(&stream);

    for lineas in lector.lines() {
        let linea = lineas.map_err(|_| ErrorComunicacion::ConnectionClosed)?;

        ejecutar_comando(&stream, &linea, &kv)?;
    }

    Ok(())
}

/// Parsea el comando y lo ejecuta.
///
/// Parsea la linea para poder identificar el comando y luego lo ejecutara sobre la vase de datos.
///
/// Devuelve un ErrorComunicacion::ConnectionClosed si falla el lock o el acceso al socket.
/// Si no reconoce el comando le envia al cliente un error del estilo UnknownCommand.
pub fn ejecutar_comando(
    stream: &TcpStream,
    linea: &str,
    kv: &Arc<Mutex<MiniKV>>,
) -> Result<(), ErrorComunicacion> {
    let linea_parseada = parsear_linea(linea);

    let (comando, args) = linea_parseada
        .split_first()
        .ok_or(ErrorComunicacion::ConnectionClosed)?;

    let mut db = kv.lock().map_err(|_| ErrorComunicacion::ConnectionClosed)?;

    let resultado = match comando.parse() {
        Ok(cmd) => match cmd {
            Comando::Set => ejecutar_set(args, &mut db),
            Comando::Get => ejecutar_get(args, &db),
            Comando::Length => ejecutar_length(args, &db),
            Comando::Snapshot => snapshot(args, &mut db),
        },
        Err(_) => Err(ErrorMiniKV::UnknownCommand),
    };

    escribir_respuesta(stream, resultado)
}

/// Envia una respuesta para el cliente a traves del socket.
///
/// Formatea la respuesta dependiendo de si es un error o exito.
///
/// Devuelve un ConnectionClosed si falla la escritura o el flush.
/// Se usa flush para que no se queden los datos en el buffer y que la respuesta no llegue al cliente en tiempo.
fn escribir_respuesta(
    mut stream: &TcpStream,
    resultado: Result<String, ErrorMiniKV>,
) -> Result<(), ErrorComunicacion> {
    let output = match resultado {
        Ok(msg) => format!("{}\n", msg),
        Err(e) => format!("{}\n", e),
    };

    stream
        .write_all(output.as_bytes())
        .map_err(|_| ErrorComunicacion::ConnectionClosed)?;

    stream
        .flush()
        .map_err(|_| ErrorComunicacion::ConnectionClosed)?;

    Ok(())
}
