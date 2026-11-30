---
description: Traduce un error del compilador al español simple
argument-hint: [error pegado o ruta del proyecto]
---
Tengo un error del compilador. $ARGUMENTS

1. Si no pegué el error, ejecuta `cargo check` en el ejercicio en el que estoy trabajando para verlo.
2. Explícalo en español simple:
   - **Qué significa** el mensaje.
   - **En qué línea** está.
   - **Por qué** Rust no lo permite: qué problema me está evitando.
3. Si es un error clásico (E0382, E0502, E0499, E0106, E0308…), dime su código, relaciónalo con lo que ya vimos y sugiéreme `rustc --explain EXXXX`.
4. **No me des el arreglo.** Dame una pista para que yo lo corrija.
5. Sugiéreme anotarlo en `notas.md` si es la primera vez que me sale.
