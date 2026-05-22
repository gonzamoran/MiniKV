use crate::{errores::ErrorMiniKV, minikv::MiniKV};
use std::str::FromStr;
pub enum Comando {
    Set,
    Get,
    Length,
    Snapshot,
}

/// https://doc.rust-lang.org/std/str/trait.FromStr.html#associatedtype.Err
impl FromStr for Comando {
    type Err = ErrorMiniKV;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "set" => Ok(Comando::Set),
            "get" => Ok(Comando::Get),
            "length" => Ok(Comando::Length),
            "snapshot" => Ok(Comando::Snapshot),
            _ => Err(ErrorMiniKV::UnknownCommand),
        }
    }
}

pub fn ejecutar_set(args: &[String], minikv: &mut MiniKV) -> Result<String, ErrorMiniKV> {
    match args {
        [clave, valor] => {
            let resultado = minikv.set(clave.clone(), Some(valor.clone()))?;
            Ok(resultado)
        }
        [clave] => {
            let resultado = minikv.set(clave.clone(), None)?;
            // println!("{}", resultado);
            Ok(resultado)
        }
        [] => Err(ErrorMiniKV::MissingArgument),
        _ => Err(ErrorMiniKV::ExtraArgument),
    }
}

pub fn ejecutar_get(args: &[String], minikv: &MiniKV) -> Result<String, ErrorMiniKV> {
    match args {
        [clave] => {
            let valor = minikv.get(clave);

            if valor == "NOT FOUND" {
                return Err(ErrorMiniKV::NotFound);
            }
            Ok(valor.to_string())
        }
        [] => Err(ErrorMiniKV::MissingArgument),
        _ => Err(ErrorMiniKV::ExtraArgument),
    }
}

pub fn ejecutar_length(args: &[String], minikv: &MiniKV) -> Result<String, ErrorMiniKV> {
    if !args.is_empty() {
        return Err(ErrorMiniKV::ExtraArgument);
    }
    let largo = minikv.length();
    //println!("{}", largo);
    Ok(largo.to_string())
}

pub fn snapshot(args: &[String], minikv: &mut MiniKV) -> Result<String, ErrorMiniKV> {
    if !args.is_empty() {
        return Err(ErrorMiniKV::ExtraArgument);
    }
    let ok = minikv.snapshot()?;
    // println!("{}", ok);
    Ok(ok)
}

#[cfg(test)]
mod comandos_test {

    use crate::comandos::ejecutar_get;
    use crate::errores::ErrorMiniKV;
    use crate::minikv::MiniKV;
    #[test]
    fn test_get_clave_no_existe_error() {
        let minikv = MiniKV::construir_minikv().unwrap();

        let args = vec![String::from("no_existo")];

        let resultado = ejecutar_get(&args, &minikv);

        assert_eq!(resultado, Err(ErrorMiniKV::NotFound));
    }
}
