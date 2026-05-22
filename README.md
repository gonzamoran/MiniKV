# MiniKV

## Comando `set`

Asocia un valor a una clave.

```bash
minikv set <clave> <valor>
```

Por ejemplo:

```bash
$ minikv set clave1 valor1
OK

$ minikv set clave2 valor2
OK
```

Si se omite el valor, entonces se desasocia el valor de la clave (`unset`).

```bash
$ minikv set clave2
OK
```

---

## Comando `get`

Obtiene el valor asociado a una clave.

```bash
minikv get <clave>
```

Por ejemplo:

```bash
$ minikv get clave1
valor1

$ minikv get clave2
NOT FOUND
```

---

## Comando `length`

Devuelve la cantidad de claves con valor.

```bash
minikv length
```

Por ejemplo:

```bash
$ minikv length
1

$ minikv set clave1
OK

$ minikv length
0
```

---

## Comando `snapshot`

Genera un snapshot del estado actual y compacta el log.

```bash
minikv snapshot
```

---

# Persistencia

El sistema utilizará dos archivos del directorio actual para persistir información:

- `.minikv.log`
- `.minikv.data`

El log contiene todas las operaciones de escritura desde el último snapshot. Por ejemplo:

```text
set clave1 valor1
set clave2 valor2
set clave2
set clave1
```

Al ser un append-only log, solo se tiene permitido escribir al final del log, sin modificar las operaciones previas.

El snapshot contiene el estado completo del store. Por ejemplo:

```text
clave1 valor1
clave2 valor2
```

Para generar un snapshot, se deberá:

1. Leer `.minikv.data` si existe y cargar los datos en memoria.
2. Leer `.minikv.log` y aplicar secuencialmente todas las operaciones.
3. Persistir el estado completo nuevamente en `.minikv.data`.
4. Truncar el log `.minikv.log`.

Es muy importante que estos archivos respeten el formato indicado.


# MiniKV Server

# Introducción

La arquitectura cliente-servidor es la predominante en internet debido a su capacidad para centralizar recursos, mejorar la seguridad y gestionar datos de forma eficiente. Permite que múltiples usuarios (clientes) accedan simultáneamente a servicios, bases de datos o aplicaciones compartidas alojadas en una máquina central (servidor), facilitando el mantenimiento, la escalabilidad y la organización de la información.

En este ejercicio se propone implementar un servidor de base de datos en Rust llamado `minikv-server`. El sistema permitirá a múltiples clientes operar sobre la misma base de datos `minikv` desarrollada previamente. La comunicación se realizará mediante sockets. Desde el lado del servidor, cada conexión se procesará en un thread distinto.

Para más información sobre concurrencia en Rust, referirse a:

- *The Rust Programming Language - Capítulo 16*
- *The Rust Programming Language - Capítulo 21*

---

# Binarios Entregables

El proyecto de Rust deberá estar compuesto por dos binarios:

- `minikv-server`
- `minikv-client`

Para más información sobre cómo estructurar el proyecto, referirse a:

- *The Rust Programming Language - Capítulo 7*

Para validar que el proyecto está bien estructurado, ejecutar:

```bash
cargo build
```

deberá generar dos binarios, uno con el nombre de `minikv-server`, y otro con el nombre de `minikv-client`.

---

# Servidor

El servidor recibirá como argumento la dirección a través de la cual escuchará conexiones entrantes de los operadores.

```bash
cargo run --bin minikv-server -- 192.168.0.0:12345
```

Al iniciar, el servidor tiene que leer el estado de `.minikv.data` y `.minikv.log` para construir la base de datos en memoria.

Se debe persistir el estado a medida que se ejecuten los comandos.

Por cada conexión entrante, el servidor debe crear un hilo nuevo para manejar esa conexión.

---

# Cliente

El cliente recibirá como argumento la dirección del servidor, y leerá las operaciones a enviar al servidor a través de `STDIN`.

```bash
cargo run --bin minikv-client -- 192.168.0.0:12345
```

El cliente deberá establecer una conexión con el servidor y enviar las operaciones secuencialmente.

No se debe validar que las operaciones sean válidas, eso es trabajo del servidor.

El resultado de las operaciones deberá imprimirse por `STDOUT`.

Ejemplo:

```text
stdin : set a b
stdout : OK

stdin : get a
stdout : b

stdin : set c d
stdout : OK

stdin : snapshot
stdout : OK
```

Deben existir timeouts para que el programa no quede colgado esperando al server, y estos deben ser constantes configurables.

---

# Errores

Los casos de error se dividen en 3 categorías:

- Error de cliente
- Error de comunicación
- Error del servidor

Los errores se imprimirán por `STDOUT`, y deberán respetar el siguiente formato:

```text
ERROR "<motivo>"
```

---

# Errores de cliente

Estos errores son recuperables, es decir que puede continuar la ejecución del programa servidor y la comunicación entre cliente y servidor.

Cuando el servidor los detecta se debe enviar el error al cliente en el formato especificado, pero manteniendo la conexión activa.

Los códigos de error son:

- `NOT FOUND`
- `EXTRA ARGUMENT`
- `MISSING ARGUMENT`
- `UNKNOWN COMMAND`

---

# Errores de comunicación

Estos implican el cierre de la comunicación con el cliente pero no afectan la ejecución del programa servidor.

Como no puede comunicarse el error con el cliente se deberá manejar por separado en ambos programas:

## En el server

Se debe imprimir el error en el formato especificado y finalizar ese hilo, pero **NO** el servidor completo.

## En el cliente

Se debe imprimir el error y finalizar la ejecución.

Los códigos de error son:

- `TIMEOUT`
- `CONNECTION CLOSED`
- `CLIENT SOCKET BINDING`

### TIMEOUT

El server tarda demasiado en contestar, lo cual puede indicar que está caído.

---

# Errores del server

Estos errores son irrecuperables e implican la finalización del programa servidor.

Los códigos de error son:

- `INVALID ARGS`
- `SERVER SOCKET BINDING`
- `INVALID DATA FILE`
- `INVALID LOG FILE`

---

# Operaciones

Las operaciones que admite el servidor son las siguientes:

- `set`
- `get`
- `length`
- `snapshot`

Los comandos siguen la misma lógica que en la entrega anterior.

---

# Protocolo de Comunicación

El protocolo de comunicación será sencillo.

El cliente y servidor intercambiarán mensajes de texto.

Para más información, ver:

- *Text-based protocols*

El protocolo permitirá enviar los comandos definidos.

Al recibir el mensaje, el servidor ejecutará el comando y responderá con el output del comando.

---

# Ejemplo 1

Consideramos un único servidor y un único cliente.

```text
client : set a b
server : OK

client : get a
server : b

client : set c d
server : OK

client : snapshot
server : OK
```

---

# Ejemplo 2

En caso de una operación inválida, respondemos con un mensaje de error e ignoramos la operación.

```text
client : set a b
server : OK

client : set a b c
server : ERROR "EXTRA ARGUMENT"

client : get a
server : b
```

---

# Ejemplo 3

En el caso de múltiples clientes vamos a poder tener operaciones intercaladas.

```text
client1 : set a b
server : OK

client2 : set a c
server : OK

client1 : get a
server : c
```

---

# Restricciones

- No se permite que el programa lance un `panic!()`.
- No se puede utilizar `.unwrap()` o `.expect()`.
- Todo caso de error deberá manejarse idiomáticamente con las estructuras y funciones brindadas por el lenguaje.
- No se permite utilizar la función `exit()`.
- Se deberá salir del programa finalizando el scope de la función `main`.
- No se permite utilizar el módulo `mem` para la manipulación de memoria.
- Para realizar un uso adecuado de memoria y respetar las reglas de ownership se deberá evitar el uso de `.clone()` y `.copy()` en las estructuras principales de datos.

---

# Requerimientos no funcionales

Los siguientes son los requerimientos no funcionales para la resolución del proyecto:

- El proyecto deberá ser desarrollado en la última versión estable de Rust (`1.94`), usando las herramientas de la biblioteca estándar.
- Se deben implementar tests unitarios.
- No se permite utilizar crates externos.
- El código fuente debe compilarse en la versión estable del compilador.
- No se permite utilizar bloques `unsafe`.
- El código deberá funcionar en ambiente Unix / Linux.
- Los programas deberán ejecutarse en la línea de comandos.
- La compilación no debe arrojar warnings del compilador, ni del linter `clippy`.
- Las funciones y los tipos de datos (`struct`, `enum`) deben estar documentados siguiendo el estándar de `cargo doc`.
- El código debe formatearse utilizando `cargo fmt`.
- Las funciones no deben tener una extensión mayor a 30 líneas.
- Si se requiriera una extensión mayor, se deberá particionarla en varias funciones.
- Cada tipo de dato implementado debe ser colocado en un módulo (archivo) independiente.
- No debe existir un busy loop.

---

# Consideraciones Finales

El proyecto deberá realizarse de manera individual.

Cualquier tipo de copia significa la expulsión automática de la materia.

No está permitido el uso de código generado por ninguna IA, ni copiar código de soluciones existentes en Internet.