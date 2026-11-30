# 🦀 Plan para aprender Rust: de principiante a avanzado
### Pensado para alguien que ya programa en JavaScript

> **Filosofía del plan:** nada de videos. Vas a aprender leyendo documentación oficial, resolviendo ejercicios y, sobre todo, **construyendo proyectos**. Rust se aprende escribiendo código y dejando que el compilador te corrija.

---

## 📋 Cómo usar este plan

- **Ritmo sugerido:** 1–2 horas al día, 5 días por semana (≈ 6 meses en total). Si tienes más tiempo, avanza más rápido. Si tienes menos, alarga las fases, pero **no te saltes los proyectos**.
- **Regla 30/70:** 30 % leyendo y 70 % escribiendo código.
- **Marca tu progreso:** cambia `[ ]` por `[x]` a medida que avances.
- **Antes de pasar de fase**, cumple el *checkpoint* de la fase actual. Si no puedes, repite los ejercicios que te costaron.
- **Lleva un diario** (`notas.md`) con los errores del compilador que te sorprendieron y cómo los resolviste. Vas a volver a él muchas veces.

---

## 🧰 Recursos (todos escritos, sin videos)

| Recurso | Para qué | Enlace |
|---|---|---|
| **The Rust Programming Language** ("el libro") | Tu texto principal | https://doc.rust-lang.org/book/ |
| El libro en español | Traducción de la comunidad | https://book.rustlang-es.org/ |
| **Rustlings** | Ejercicios cortos en tu terminal | https://github.com/rust-lang/rustlings |
| **Rust by Example** | Ejemplos rápidos por tema | https://doc.rust-lang.org/rust-by-example/ |
| **Exercism (track de Rust)** | Ejercicios con mentoría gratuita | https://exercism.org/tracks/rust |
| **Comprehensive Rust** (Google) | Repaso compacto y bien organizado | https://google.github.io/comprehensive-rust/ |
| **Documentación estándar** | Referencia diaria | https://doc.rust-lang.org/std/ |
| **Tokio Tutorial** | Programación async | https://tokio.rs/tokio/tutorial |
| **Learning Rust With Entirely Too Many Linked Lists** | Ownership y punteros a fondo | https://rust-unofficial.github.io/too-many-lists/ |
| **The Rustonomicon** | `unsafe` y temas avanzados | https://doc.rust-lang.org/nomicon/ |
| **The Little Book of Rust Macros** | Macros declarativas | https://veykril.github.io/tlborm/ |
| *Rust for Rustaceans* (Jon Gjengset, libro) | Nivel avanzado (opcional, de pago) | — |

---

## 🔁 Tu mapa mental: de JavaScript a Rust

Ten esta tabla a mano durante las primeras semanas:

| JavaScript / TypeScript | Rust | Nota |
|---|---|---|
| `npm` / `package.json` | `cargo` / `Cargo.toml` | Cargo compila, prueba, formatea y publica |
| paquete de npm | *crate* (en crates.io) | |
| `let` / `const` | `let` / `let mut` | En Rust **todo es inmutable por defecto** |
| `null` / `undefined` | `Option<T>` (`Some` / `None`) | No existe `null`: el compilador te obliga a manejar el caso vacío |
| `try/catch`, `throw` | `Result<T, E>` y el operador `?` | Los errores son valores, no excepciones |
| `class` | `struct` + `impl` | No hay herencia |
| `interface` (TS) | `trait` | Más poderosos: puedes implementarlos para tipos ajenos |
| Union types (TS) `A \| B` | `enum` con datos | Combinado con `match`, es de lo mejor de Rust |
| `switch` | `match` | Exhaustivo: el compilador te avisa si olvidas un caso |
| Generics (TS) | Generics + *trait bounds* | Se resuelven en compilación (sin costo en ejecución) |
| `array.map().filter()` | `iter().map().filter().collect()` | Iteradores *lazy* y sin costo extra |
| Arrow functions | Closures `\|x\| x + 1` | Capturan variables por referencia, por mutable o por valor |
| `Promise` / `async/await` | `Future` / `async/await` + runtime (Tokio) | Rust no trae un runtime async incluido |
| Garbage collector | **Ownership + borrowing** | El concepto nuevo más importante |
| `string` | `String` (dueño) y `&str` (préstamo) | Te va a confundir al principio, es normal |
| `Object` / `Map` | `HashMap<K, V>` | |
| ESLint / Prettier | `cargo clippy` / `cargo fmt` | |
| Jest | `cargo test` (incluido) | Los tests viven en el mismo archivo |
| Node.js en servidor | Axum / Actix + Tokio | |
| Código para el navegador | WebAssembly (`wasm-pack`) | Puedes usar Rust desde tu JS |

---

## ⚙️ Fase 0: Preparación (2–3 días)

**Objetivo:** tener un entorno cómodo y entender Cargo.

- [x] Instala Rust con `rustup`: https://rustup.rs
- [ ] Crea el hábito sin editor inteligente: `cargo fmt` para formatear y `cargo check` / `cargo clippy` para ver errores
- [ ] Lee el capítulo 1 del libro (instalación, Hello World, Cargo)
- [ ] Ejecuta y entiende: `cargo new`, `cargo run`, `cargo build --release`, `cargo check`, `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc --open`
- [ ] Instala Rustlings y haz el primer ejercicio
- [ ] Crea un repositorio `aprendiendo-rust` en GitHub donde vas a subir todo

**Checkpoint:** puedes crear un proyecto nuevo, añadir una dependencia (por ejemplo `rand`) en `Cargo.toml` y usarla.

---

## 🌱 Fase 1: Fundamentos (semanas 1–3)

### Semana 1: Sintaxis básica y el primer juego
**Lectura:** libro, capítulos 2 y 3

- [ ] Capítulo 2: el juego de adivinar el número (escríbelo tú, no lo copies)
- [ ] Capítulo 3: variables, mutabilidad, *shadowing*, tipos escalares y compuestos, funciones, control de flujo
- [ ] Rustlings: `variables`, `functions`, `if`, `primitive_types`

**⚠️ Diferencias con JS que debes interiorizar:**
- En Rust casi todo es una **expresión**: `let x = if a { 1 } else { 2 };`
- La última línea de una función **sin `;`** es el valor de retorno.
- Los números tienen tipos concretos (`i32`, `u8`, `f64`, `usize`…) y **no se convierten solos**. Usa `as` o `.into()`.

**Mini-ejercicios:**
- [ ] Conversor de temperaturas Celsius ↔ Fahrenheit
- [ ] Generador del n-ésimo número de Fibonacci (iterativo y recursivo)
- [ ] FizzBuzz usando `match` sobre una tupla `(n % 3, n % 5)`

### Semana 2: Ownership y borrowing 🔥 (lo más importante del plan)
**Lectura:** libro, capítulo 4. Léelo **dos veces**.

- [ ] Las 3 reglas del ownership (escríbelas en tu diario con tus propias palabras)
- [ ] *Move* vs *Copy* vs *Clone*
- [ ] Referencias `&T` y `&mut T`. Regla: **muchos lectores o un solo escritor**
- [ ] *Slices*: `&str` y `&[T]`
- [ ] Rustlings: `move_semantics`, `vecs`, `strings`

**🧠 Para tu cerebro de JS:**
En JS, `const b = a` con un objeto crea **dos referencias al mismo objeto**. En Rust, `let b = a;` con un `String` **mueve** el valor y `a` deja de ser usable. No hay dos dueños. Si quieres copiar, debes ser explícito con `.clone()`.

**Mini-ejercicios:**
- [ ] Función `primera_palabra(s: &str) -> &str`
- [ ] Función que reciba `&mut Vec<i32>` y duplique cada elemento sin devolver nada
- [ ] Escribe a propósito 5 programas que **no compilen** por ownership. Lee cada error con calma y arréglalo. Anota los errores en tu diario.

### Semana 3: Structs, enums y pattern matching
**Lectura:** libro, capítulos 5 y 6

- [ ] Structs, métodos e `impl`, funciones asociadas (`::new()`)
- [ ] Enums con datos, `Option<T>`, `match`, `if let`, `let else`
- [ ] Rustlings: `structs`, `enums`, `options`
- [ ] `#[derive(Debug, Clone, PartialEq)]` y `println!("{:?}", x)`

**🧠 Para tu cerebro de JS:**
Un `enum` de Rust es como un *discriminated union* de TypeScript, pero el compilador **garantiza** que manejes todos los casos.

```rust
enum Evento {
    Click { x: i32, y: i32 },
    Tecla(char),
    Salir,
}
```

**Mini-ejercicios:**
- [ ] Modela un `Rectangulo` con métodos `area()`, `perimetro()` y `puede_contener(&otro)`
- [ ] Modela una máquina de estados de un semáforo con un `enum` y un método `siguiente()`
- [ ] Modela con enums las respuestas de una API: `Cargando`, `Exito(datos)`, `Error(mensaje)`

### ✅ Checkpoint de la Fase 1
Puedes explicar en voz alta, sin mirar notas:
1. ¿Qué pasa con un `String` cuando lo pasas a una función por valor?
2. ¿Por qué no puedes tener un `&mut` y un `&` al mismo tiempo?
3. ¿Qué ventaja tiene `Option<T>` sobre `null`?

---

## 🌿 Fase 2: Rust práctico (semanas 4–7)

### Semana 4: Organización del código y colecciones
**Lectura:** libro, capítulos 7 y 8

- [ ] Módulos, `mod`, `pub`, `use`, crates de librería vs binarios
- [ ] `Vec<T>`, `String`, `HashMap<K, V>`, y la API *entry*: `map.entry(k).or_insert(0)`
- [ ] Rustlings: `modules`, `hashmaps`

**Mini-ejercicios:**
- [ ] Dada una lista de enteros, devuelve la mediana y la moda
- [ ] Convierte palabras a "pig latin"
- [ ] Contador de frecuencia de palabras de un texto, ordenado de mayor a menor

### Semana 5: Manejo de errores
**Lectura:** libro, capítulo 9

- [ ] `panic!` vs `Result`: cuándo usar cada uno
- [ ] El operador `?` (es como un `await` para los errores: propaga el error hacia arriba)
- [ ] Errores personalizados con un `enum` + `impl std::fmt::Display`
- [ ] Prueba las crates **`thiserror`** (para librerías) y **`anyhow`** (para aplicaciones)
- [ ] Rustlings: `error_handling`
- [ ] Evita `.unwrap()` en código real. Usa `?`, `match`, o como mínimo `.expect("mensaje claro")`

### Semana 6: Generics, traits y lifetimes
**Lectura:** libro, capítulo 10

- [ ] Generics en funciones, structs y enums
- [ ] Traits: definir, implementar, implementaciones por defecto
- [ ] Trait bounds: `fn f<T: Display + Clone>(x: T)`, `impl Trait`, cláusula `where`
- [ ] Traits estándar importantes: `Debug`, `Display`, `Clone`, `Copy`, `PartialEq`, `Default`, `From`/`Into`
- [ ] **Lifetimes** (`'a`): solo entiende la idea por ahora. Le dicen al compilador cuánto tiempo vive una referencia.
- [ ] Rustlings: `generics`, `traits`, `lifetimes`

**Mini-ejercicios:**
- [ ] Trait `Forma` con `area()`, implementado para `Circulo`, `Cuadrado` y `Triangulo`
- [ ] Función genérica `mayor<T: PartialOrd>(lista: &[T]) -> &T`
- [ ] Función `la_mas_larga<'a>(a: &'a str, b: &'a str) -> &'a str` y explica por qué necesita `'a`

### Semana 7: Tests, closures e iteradores
**Lectura:** libro, capítulos 11 y 13

- [ ] Tests unitarios (`#[cfg(test)]`, `#[test]`, `assert_eq!`) y tests de integración en `/tests`
- [ ] Closures y los traits `Fn`, `FnMut`, `FnOnce`
- [ ] Iteradores: `iter()`, `iter_mut()`, `into_iter()`, `map`, `filter`, `fold`, `zip`, `enumerate`, `collect`
- [ ] Rustlings: `tests`, `iterators`

**🧠 Para tu cerebro de JS:**
`arr.filter(x => x > 2).map(x => x * 2)` se escribe en Rust así:
```rust
let resultado: Vec<i32> = v.iter().filter(|&&x| x > 2).map(|&x| x * 2).collect();
```
Los iteradores de Rust son *lazy*: no hacen nada hasta que llamas `collect()`, `sum()`, `for`, etc.

**Mini-ejercicios:**
- [ ] Reescribe con iteradores (sin `for`) 5 funciones que hayas escrito antes con bucles
- [ ] Implementa el trait `Iterator` para un struct `Contador` que vaya de 1 a N

### 🛠️ Proyecto 1: `minigrep` mejorado (fin de la semana 7)
- [ ] Sigue el capítulo 12 del libro para construir la base
- [ ] Añade: búsqueda con expresiones regulares (crate `regex`), colores en la salida (crate `colored`), y argumentos con **`clap`**
- [ ] Tests unitarios para la lógica de búsqueda
- [ ] Cero `unwrap()` fuera de los tests
- [ ] `cargo clippy` sin advertencias
- [ ] README con instrucciones de uso

### ✅ Checkpoint de la Fase 2
- Terminaste **todo** Rustlings.
- Puedes escribir una CLI pequeña sin consultar el libro a cada paso.
- Entiendes por qué `?` solo funciona en funciones que devuelven `Result` u `Option`.

---

## 🌳 Fase 3: Rust intermedio (semanas 8–12)

### Semana 8: Smart pointers
**Lectura:** libro, capítulo 15

- [ ] `Box<T>`: datos en el heap y tipos recursivos
- [ ] `Rc<T>`: múltiples dueños (conteo de referencias)
- [ ] `RefCell<T>`: mutabilidad interior y préstamos verificados en ejecución
- [ ] `Rc<RefCell<T>>` y `Weak<T>` para evitar ciclos
- [ ] Traits `Deref` y `Drop`
- [ ] Rustlings: `smart_pointers`

**Mini-ejercicios:**
- [ ] Lista enlazada con `Box`
- [ ] Árbol donde los hijos conocen al padre (`Rc` + `Weak` + `RefCell`)
- [ ] Lee los capítulos 1–3 de *Too Many Linked Lists*

### Semana 9: Concurrencia
**Lectura:** libro, capítulo 16

- [ ] Hilos con `std::thread::spawn` y `move` closures
- [ ] Canales `mpsc` (paso de mensajes)
- [ ] `Arc<Mutex<T>>` y `RwLock`
- [ ] Traits `Send` y `Sync`: por qué Rust evita las *data races* en compilación
- [ ] Prueba la crate **`rayon`**: cambia `.iter()` por `.par_iter()` y compara tiempos

**🧠 Para tu cerebro de JS:**
JS tiene un solo hilo con *event loop* (los Web Workers no comparten memoria). En Rust puedes tener hilos reales que comparten memoria, y el compilador te garantiza que lo hagas de forma segura.

**Mini-ejercicio:**
- [ ] Calcula los números primos hasta 10 000 000 en un hilo, en N hilos y con `rayon`. Mide los tiempos con `std::time::Instant`.

### Semana 10: Patrones avanzados y programación orientada a objetos en Rust
**Lectura:** libro, capítulos 17, 18 y 19

- [ ] Trait objects: `Box<dyn Trait>` vs generics (despacho dinámico vs estático)
- [ ] Patrón *State* y patrón *Builder* en Rust
- [ ] Pattern matching avanzado: *guards*, `@` bindings, desestructuración anidada
- [ ] Traits avanzados: tipos asociados, sobrecarga de operadores (`Add`, `Index`…)
- [ ] Patrón *newtype* (`struct Metros(f64);`)

### Semanas 11–12: 🛠️ Proyecto 2: gestor de tareas en la terminal (TUI)
Una app tipo *todo* con interfaz en la terminal y persistencia.

- [ ] Interfaz con **`ratatui`** + `crossterm`
- [ ] Persistencia en JSON con **`serde`** + `serde_json` (así se hace `JSON.parse`/`JSON.stringify` en Rust)
- [ ] Funciones: crear, editar, completar, borrar, filtrar por estado y prioridad
- [ ] Arquitectura en módulos: `modelo`, `almacenamiento`, `ui`, `app`
- [ ] Errores propios con `thiserror`
- [ ] Tests para la lógica de negocio (sin la UI)
- [ ] GitHub Actions que ejecute `cargo fmt --check`, `cargo clippy` y `cargo test`

### ✅ Checkpoint de la Fase 3
- Sabes cuándo elegir `Box`, `Rc`, `Arc`, `RefCell` o `Mutex`.
- Sabes explicar la diferencia entre `impl Trait` y `dyn Trait`.
- Tu Proyecto 2 funciona y tiene CI.

---

## 🌲 Fase 4: Async y Rust para la web (semanas 13–18)

Aquí tu experiencia con JS te da ventaja: ya conoces `async/await`, HTTP y APIs REST.

### Semana 13: Fundamentos de async
- [ ] Lee el tutorial oficial de Tokio completo: https://tokio.rs/tokio/tutorial
- [ ] Qué es un `Future` y por qué es *lazy* (a diferencia de una `Promise`, que arranca al crearse)
- [ ] `#[tokio::main]`, `tokio::spawn`, `join!`, `select!`
- [ ] Canales async (`tokio::sync::mpsc`, `oneshot`, `broadcast`)
- [ ] Lee el capítulo de async del libro (capítulo 17 en ediciones recientes)

**🧠 Para tu cerebro de JS:**

| JS | Rust (Tokio) |
|---|---|
| `Promise.all([a, b])` | `tokio::join!(a, b)` |
| `Promise.race([a, b])` | `tokio::select! { ... }` |
| `setTimeout` | `tokio::time::sleep` |
| `fetch` | crate `reqwest` |

**Mini-ejercicio:**
- [ ] Cliente que haga 20 peticiones HTTP concurrentes con `reqwest` a una API pública y muestre el tiempo total

### Semana 14: Servidor de chat con TCP
- [ ] Servidor de chat por TCP con Tokio (varios clientes que se conectan y se envían mensajes)
- [ ] Usa `broadcast` para repartir los mensajes
- [ ] Maneja desconexiones sin que se caiga el servidor

### Semanas 15–17: 🛠️ Proyecto 3: API REST completa (tu "Express en Rust")
Construye el backend de algo que ya hayas hecho en Node.js (un blog, un acortador de URLs, un gestor de gastos…).

- [ ] Framework web: **`axum`**
- [ ] Base de datos: PostgreSQL con **`sqlx`** (consultas verificadas en compilación) y migraciones
- [ ] Serialización con `serde`; validación de entrada
- [ ] Autenticación con JWT (`jsonwebtoken`) y contraseñas con `argon2`
- [ ] Middleware: logs con **`tracing`**, CORS y *rate limiting* con `tower-http`
- [ ] Configuración por variables de entorno
- [ ] Manejo de errores centralizado (un `enum AppError` que implemente `IntoResponse`)
- [ ] Tests de integración de los endpoints
- [ ] `Dockerfile` *multi-stage* y despliegue (Fly.io, Railway, Shuttle o un VPS)
- [ ] **Bonus:** conecta un frontend en JS/React que ya tengas a esta API

### Semana 18: Rust + JavaScript con WebAssembly
- [ ] Lee *The `wasm-bindgen` Guide* y el *Rust and WebAssembly Book*
- [ ] Usa `wasm-pack` para compilar una librería de Rust a un paquete de npm
- [ ] Mini-proyecto: implementa algo costoso (procesar una imagen, un parser de Markdown, el Juego de la Vida de Conway) en Rust, llámalo desde una app de JS y **compara el rendimiento** con la versión en JS puro

### ✅ Checkpoint de la Fase 4
- Tienes una API en Rust desplegada y funcionando.
- Puedes explicar en qué se diferencia el modelo async de Rust del de JS.

---

## 🏔️ Fase 5: Rust avanzado (semanas 19–24)

### Semana 19: Lifetimes y el sistema de tipos a fondo
- [ ] Lifetimes en structs (`struct Parser<'a> { input: &'a str }`)
- [ ] Reglas de elisión de lifetimes
- [ ] `'static` y qué significa realmente
- [ ] Varianza y *subtyping* (léelo en el Rustonomicon)
- [ ] Lee el resto de *Too Many Linked Lists*

### Semana 20: Macros
- [ ] Macros declarativas con `macro_rules!` (*The Little Book of Rust Macros*)
- [ ] Introducción a macros procedurales: `derive` personalizado con `syn` y `quote`
- [ ] Ejercicio: crea `#[derive(MiDebug)]` que imprima los campos de un struct
- [ ] Ejercicio: el taller *proc-macro-workshop* de David Tolnay: https://github.com/dtolnay/proc-macro-workshop

### Semana 21: `unsafe` y FFI
- [ ] Lee los primeros capítulos del **Rustonomicon**
- [ ] Punteros crudos, bloques `unsafe` y las invariantes que **tú** debes garantizar
- [ ] FFI: llama a una función de C desde Rust y viceversa
- [ ] Ejecuta tus tests con **Miri** (`cargo +nightly miri test`) para detectar comportamiento indefinido

### Semana 22: Rendimiento
- [ ] Benchmarks con **`criterion`**
- [ ] Perfilado con `cargo flamegraph`
- [ ] Stack vs heap, evitar `clone()` innecesarios, `Cow<'_, str>`, `with_capacity`
- [ ] Revisa *The Rust Performance Book*: https://nnethercote.github.io/perf-book/
- [ ] Ejercicio: toma tu Proyecto 1 o 3, mídelo, optimízalo y documenta la mejora

### Semanas 23–24: 🛠️ Proyecto final (elige uno)
Escoge el que más te motive:

- [ ] **Opción A: Intérprete de un lenguaje** siguiendo *Crafting Interpreters* (https://craftinginterpreters.com), traduciendo la parte en Java a Rust. Lexer, parser, AST y evaluador.
- [ ] **Opción B: Base de datos clave-valor** con persistencia en disco, un protocolo TCP propio y lecturas concurrentes (inspírate en Redis).
- [ ] **Opción C: Herramienta de desarrollo para el ecosistema JS:** un linter, formateador o bundler pequeño en Rust (como lo que hacen SWC, Biome, Rolldown u Oxc).
- [ ] **Opción D: Contribuir a código abierto:** busca issues con la etiqueta `good first issue` en proyectos como `ripgrep`, `ratatui`, `axum`, `biome` u `oxc`, y logra que te acepten al menos un pull request.

---

## 🏁 Después de las 24 semanas

- [ ] Lee *Rust for Rustaceans* (Jon Gjengset): el siguiente nivel
- [ ] Resuelve **Advent of Code** en Rust (https://adventofcode.com), incluso de años anteriores
- [ ] Haz los ejercicios de Exercism y pide mentoría en los más difíciles
- [ ] Publica una crate propia en **crates.io**
- [ ] Especialízate: sistemas embebidos (*The Embedded Rust Book*), videojuegos (**Bevy**), blockchain (Solana, Stylus), escritorio (**Tauri**: frontend en JS + backend en Rust, ideal para ti)

---

## 💡 Consejos finales

1. **Lee los errores del compilador completos.** Los de Rust son de los mejores que existen: casi siempre te dicen exactamente qué hacer. Usa `rustc --explain E0382` (o el código que te salga) para ver la explicación larga.
2. **No pelees contra el borrow checker; escúchalo.** Si algo es muy difícil de expresar, quizás el diseño necesita cambiar.
3. **Al principio, `.clone()` está bien.** Primero haz que funcione, después optimiza.
4. **Usa `cargo clippy` siempre.** Te enseña Rust idiomático.
5. **Lee código de otros.** Explora el código fuente de crates populares desde docs.rs (botón *Source*).
6. **No intentes escribir Rust como si fuera JavaScript.** Estructuras con muchas referencias cruzadas (como el DOM o un grafo de objetos) son difíciles en Rust. Piensa en datos, propiedad clara e índices.
7. **Pide ayuda:** el foro oficial (https://users.rust-lang.org) y la comunidad en español (https://rustlang-es.org) son muy amigables.

---

## 📊 Resumen del plan

| Fase | Semanas | Tema | Proyecto |
|---|---|---|---|
| 0 | 0 | Preparación | — |
| 1 | 1–3 | Fundamentos y ownership | Ejercicios |
| 2 | 4–7 | Rust práctico | `minigrep` mejorado |
| 3 | 8–12 | Intermedio: smart pointers, concurrencia | Gestor de tareas TUI |
| 4 | 13–18 | Async, web y WebAssembly | API REST + módulo WASM |
| 5 | 19–24 | Avanzado: macros, unsafe, rendimiento | Proyecto final |

**¡Éxito! 🦀**
