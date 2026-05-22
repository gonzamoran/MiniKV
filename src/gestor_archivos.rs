use std::fs::File;
use std::fs::OpenOptions;
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::comandos::Comando;
use crate::errores::ErrorMiniKV;

/// Encargado de la persistencia de los datos.
///
/// Maneja toda la lectura y escritura de los archivos.
/// Usa 2 archivos.
///
/// .minikv.log: Un registro, append-only, donde se anotan todas las operaciones validas.
/// .minikv.data: Un archivo que guarda el estado del minikv. Se actualiza luego de cada snapshot.
pub struct GestorArchivos {
    archivo_log: File,
}

impl GestorArchivos {
    pub fn new() -> Result<GestorArchivos, ErrorMiniKV> {
        let path_log = Path::new(".minikv.log");

        match OpenOptions::new().create(true).append(true).open(path_log) {
            Ok(log) => Ok(GestorArchivos { archivo_log: log }),
            Err(_) => Err(ErrorMiniKV::InvalidLogFile),
        }
    }

    /// Escribe una operacion en el archivo .minikv.log
    ///
    /// Formatea clave y valor y los guarda en el archivo para la persistencia.
    ///
    /// # Errors
    /// Devuelve ErrorMiniKV::InvalidLogFile si hay un error en la escritura.
    pub fn registar_set(&mut self, clave: &str, valor: &str) -> Result<(), ErrorMiniKV> {
        let clave_formateada = formatear_linea(clave);
        let valor_formateado = formatear_linea(valor);

        match writeln!(
            self.archivo_log,
            "set {} {}",
            clave_formateada, valor_formateado
        ) {
            Ok(_) => Ok(()),
            Err(_) => Err(ErrorMiniKV::InvalidLogFile),
        }
    }

    /// Escribe una operacion de unset en el archivo .minikv.log
    ///
    /// Formatea la clave y la escibre en el archivo .log, como no se le pasa una clave para ser guardada/actualizada
    /// se eliminara su contenido en el proximo snapshot.
    ///
    /// # Errors
    /// Devuelve ErrorMiniKV::InvalidLogFile si hay un error en la escritura.
    pub fn registrar_unset(&mut self, clave: &str) -> Result<(), ErrorMiniKV> {
        let clave_formateada = formatear_linea(clave);

        match writeln!(self.archivo_log, "set {}", clave_formateada) {
            Ok(_) => Ok(()),
            Err(_) => Err(ErrorMiniKV::InvalidLogFile),
        }
    }

    /// Reconstruye el historial completo del minikv.
    ///
    /// Primero lee el archivo .minikv.data y despues las operaciones que esten en .miniikv.log para que se apliquen luego de lo que este en .data
    /// Si los archivos no existen, los crea de cero asumiendo que es la primera vez que se ejecuta.
    pub fn cargar_datos(&self) -> Result<Vec<(String, Option<String>)>, ErrorMiniKV> {
        let mut historial = Vec::new();

        let datos_data = cargar_data(".minikv.data")?;
        for tupla in datos_data {
            historial.push(tupla);
        }

        let operaciones_log = cargar_log(".minikv.log")?;
        for tupla in operaciones_log {
            historial.push(tupla);
        }

        Ok(historial)
    }

    /// Guarda todas las claves activas en .minikv.dat y recrea el .minikv.log en blanco.
    /// Leer .minikv.data si existe y cargar los datos en memoria.
    /// Leer .minikv.log y aplicar secuencialmente todas las operaciones.
    /// Persistir el estado completo nuevamente en .minikv.data.
    /// Truncar el log .minikv.log.
    pub fn generar_snapshot(
        &mut self,
        hash: &std::collections::HashMap<String, String>,
    ) -> Result<(), ErrorMiniKV> {
        let mut archivo_data = match std::fs::File::create(".minikv.data") {
            Ok(archivo) => archivo,
            Err(_) => Err(ErrorMiniKV::InvalidDataFile)?,
        };

        for (clave, valor) in hash {
            let clave_formateada = formatear_linea(clave);
            let valor_formateado = formatear_linea(valor);

            match writeln!(archivo_data, "{} {}", clave_formateada, valor_formateado) {
                Ok(_) => {}
                Err(_) => Err(ErrorMiniKV::InvalidDataFile)?,
            }
        }

        self.archivo_log = match std::fs::File::create(".minikv.log") {
            Ok(archivo) => archivo,
            Err(_) => Err(ErrorMiniKV::InvalidLogFile)?,
        };

        Ok(())
    }
}

/// Divide un comando en sus respectivas partes y los guarda en un vector.
///
///
/// Permite que se guarden valores con espacios (dentro de comillas) y los trata como un unico comando.
pub fn parsear_linea(linea: &str) -> Vec<String> {
    let mut argumentos = Vec::new();
    let mut actual = String::new();
    let mut dentro_comillas = false;
    let mut barra_invertida = false;

    for char in linea.chars() {
        if barra_invertida {
            actual.push(char);
            barra_invertida = false;
            continue;
        }
        match char {
            '\\' => barra_invertida = true,
            '"' => dentro_comillas = !dentro_comillas,

            ' ' if !dentro_comillas => {
                if !actual.is_empty() {
                    argumentos.push(actual);
                    actual = String::new();
                }
            }
            _ => actual.push(char),
        }
    }
    if !actual.is_empty() {
        argumentos.push(actual);
    }
    argumentos
}

fn formatear_linea(linea: &str) -> String {
    let mut resultado = String::new();
    resultado.push('"');

    for char in linea.chars() {
        match char {
            '"' | '\\' => {
                resultado.push('\\');
                resultado.push(char);
            }
            _ => resultado.push(char),
        }
    }

    resultado.push('"');
    resultado
}

/// Abre un archivo. lo lee linea por linea y guarda sus operaciones.
///
/// Usa parsear_linea para separar la clave del valor, devolviendo un vector con todas las operaciones que deben ser procesadas.
fn cargar_data(path: &str) -> Result<Vec<(String, Option<String>)>, ErrorMiniKV> {
    let mut operaciones = Vec::new();
    let ruta = Path::new(path);

    if !ruta.exists() {
        return Ok(Vec::new());
    }

    let archivo = File::open(ruta).map_err(|_| ErrorMiniKV::InvalidDataFile)?;
    let lector = BufReader::new(archivo);

    for linea in lector.lines() {
        let linea = linea.map_err(|_| ErrorMiniKV::InvalidDataFile)?;
        let linea_parseada = parsear_linea(&linea);

        if linea_parseada.is_empty() {
            continue;
        }

        match linea_parseada.as_slice() {
            [clave, valor] if clave != "set" => {
                operaciones.push((clave.clone(), Some(valor.clone())));
            }
            _ => return Err(ErrorMiniKV::InvalidDataFile),
        }
    }
    Ok(operaciones)
}

fn cargar_log(path: &str) -> Result<Vec<(String, Option<String>)>, ErrorMiniKV> {
    let mut operaciones = Vec::new();
    let ruta = Path::new(path);
    let archivo = File::open(ruta).map_err(|_| ErrorMiniKV::InvalidLogFile)?;
    let lector = BufReader::new(archivo);

    for linea in lector.lines() {
        let linea = linea.map_err(|_| ErrorMiniKV::InvalidLogFile)?;
        let linea_parseada = parsear_linea(&linea);
        if linea_parseada.is_empty() {
            continue;
        }

        if let Some(comando_str) = linea_parseada.first() {
            let comando: Comando = comando_str.parse()?;
            match (comando, linea_parseada.as_slice()) {
                (Comando::Set, [_, clave]) => {
                    operaciones.push((clave.clone(), None));
                }
                (Comando::Set, [_, clave, valor]) => {
                    operaciones.push((clave.clone(), Some(valor.clone())));
                }
                _ => return Err(ErrorMiniKV::InvalidLogFile),
            }
        } else {
            continue;
        }
    }
    Ok(operaciones)
}

#[cfg(test)]
mod tests {

    use std::fs;

    use crate::{
        errores::ErrorMiniKV,
        gestor_archivos::{cargar_data, cargar_log, parsear_linea},
    };

    #[test]
    fn test_parsear_linea_sin_comillas() {
        let linea = "set Club SanLorenzo";

        let resultado = parsear_linea(linea);

        let resultado_esperado = vec!["set", "Club", "SanLorenzo"];
        assert_eq!(resultado, resultado_esperado);
    }

    #[test]
    fn test_parsear_clave_con_comillas_intermedias() {
        let linea = "set \"hola mundo\" \"chau mundo\"";
        let resultado = parsear_linea(linea);
        let resultado_esperado = vec!["set", "hola mundo", "chau mundo"];

        assert_eq!(resultado, resultado_esperado);
    }

    #[test]
    fn test_parsear_espacios() {
        let linea = "set \"San Lorenzo\"";
        let resultado = parsear_linea(linea);
        let resultado_esperado = vec!["set", "San Lorenzo"];
        assert_eq!(resultado, resultado_esperado);
    }

    #[test]
    fn test_data_rechaza_comandos_e_incompletos() {
        let path = "test_minikv.data";
        std::fs::write(path, "set clave valor\n").unwrap();
        let resultado = cargar_data(path);

        assert!(resultado == Err(ErrorMiniKV::InvalidDataFile));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_log_rechaza_comandos_invalidos() {
        let path = "test_minikv.log";
        std::fs::write(path, "get clave\n").unwrap();
        let resultado = cargar_log(path);

        assert!((resultado == Err(ErrorMiniKV::InvalidLogFile)));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_log_rechaza_argumentos_extra() {
        let path = "test_extra.log";

        fs::write(path, "set clave valor extra\n").unwrap();

        let resultado = cargar_log(path);

        assert!(resultado == Err(ErrorMiniKV::InvalidLogFile));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_log_unset() {
        let path = "test_unset.log";
        fs::write(path, "set clave\n").unwrap();

        let resultado = cargar_log(path);

        assert!(resultado.is_ok());

        let _ = fs::remove_file(path);
    }
}
