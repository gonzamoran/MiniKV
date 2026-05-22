use crate::errores::ErrorMiniKV;
use crate::gestor_archivos::GestorArchivos;
use std::collections::HashMap;

const NO_ENCONTRADA: &str = "NOT FOUND";
const MINIKV_VACIO: usize = 0;

/// Mantiene el estado act de los datos usando un Hash y usa un GestorArchivos para poder persistir los cambios y que se hagan de forma segunra.
pub struct MiniKV {
    hash: HashMap<String, String>,
    gestor: GestorArchivos,
}

impl MiniKV {
    /// Inicializa el MiniKV y recupera el estado anterior desde el disco.
    ///
    /// Busca los archivos .data y .log, si existen ve todas las operaciones para reconstruir el diccionario tal como estaba la ultima vez.
    ///
    /// # Errores
    /// Devuelve ErrorMiniKV::InvalidDataFile si ocurre un error al intentar leer el archivo .data
    /// Devuelve ErrorMiniKV::InvalidLogFile si falla la lectura del registro de todas las operaciones
    pub fn construir_minikv() -> Result<MiniKV, ErrorMiniKV> {
        let gestor = GestorArchivos::new()?;

        let mut hash = HashMap::new();

        let historial = gestor.cargar_datos()?;

        for (clave, valor) in historial {
            match valor {
                Some(valor) => {
                    hash.insert(clave, valor);
                }
                None => {
                    hash.remove(&clave);
                }
            }
        }
        Ok(MiniKV { hash, gestor })
    }

    /// Guarda o elimina un valor asociado a una clave en el minikv.
    ///
    /// Si se pasa un valor, la clave se guarda o se actualiza. Si no se pasa nignun valor se borra la clave.
    ///
    /// Devuelve un InvalidLogFile si falla cuando intenta registrar en .minikv.log
    pub fn set(&mut self, clave: String, valor: Option<String>) -> Result<String, ErrorMiniKV> {
        match valor {
            None => {
                self.gestor.registrar_unset(&clave)?;
                self.hash.remove(&clave);
            }
            Some(v) => {
                self.gestor.registar_set(&clave, &v)?;
                self.hash.insert(clave, v);
            }
        }

        Ok(String::from("OK"))
    }

    /// Obtiene el valor asociado a una clave pasada por parametro.
    ///
    /// Se busca en el hash la clave y devuelve, si la encuentra, al valor asociado, en caso de no encontrarla devuelve NOT FOUND.
    pub fn get(&self, clave: &str) -> &str {
        match self.hash.get(clave) {
            None => NO_ENCONTRADA,
            Some(v) => v,
        }
    }

    /// Devuelve la cantidad de claves con valor que fueron guardadas.
    ///
    ///No cuenta las claves que fueron borras, son ignoradas, Solo las que estan activas.
    ///
    pub fn length(&self) -> usize {
        if self.hash.is_empty() {
            MINIKV_VACIO
        } else {
            self.hash.len()
        }
    }

    /// Trunca el historial de operaciones.
    ///
    /// Escribe el estado actual en el archivo .minikv.data,
    /// despues deja vacio el archivo .minikv.log
    ///
    /// # Errors
    /// Devuelve ErrorMiniKV::InvalidDataFile si falla al crear o escribir el .minikv.data
    /// Devuelve ErrorMiniKV::InvalidLogFile si falla al recrear el log vacio.
    pub fn snapshot(&mut self) -> Result<String, ErrorMiniKV> {
        self.gestor.generar_snapshot(&self.hash)?;

        Ok(String::from("OK"))
    }
}
