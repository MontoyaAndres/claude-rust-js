# 🦀 Cómo usar esta carpeta con Claude Code

Esta carpeta convierte a Claude Code en tu **tutor de Rust**: te explica todo de forma simple, te compara con JavaScript, te da pistas y revisa tu código, pero **tú escribes el código**.

## 1. Preparación (una sola vez)
1. Descomprime esta carpeta donde guardes tus proyectos.
2. Instala Rust: https://rustup.rs
3. Usa **nano** tal cual, sin configuración especial.
4. (Opcional) Inicia git: `git init`. Así guardas tu historial de aprendizaje.

## 2. Cada sesión de estudio
- **Ventana 1:** una terminal dentro de esta carpeta con `claude` ejecutándose.
- **Ventana 2:** otra terminal con **nano**, donde tú programas.

Escribe `/empezar` en Claude Code y sigue la conversación.

> Claude Code lee automáticamente `CLAUDE.md`, que tiene todas las reglas de cómo debe enseñarte.

## 3. Comandos disponibles

| Comando | Para qué sirve |
|---|---|
| `/empezar` | Inicia la sesión: te dice dónde vas y qué toca hoy |
| `/siguiente` | Pasa al siguiente tema o ejercicio del plan |
| `/explicar ownership` | Explica cualquier concepto, simple y comparado con JS |
| `/pista` | Te da una pista (cada vez más concreta) sin darte la solución |
| `/revisar` | Revisa tu código: qué hiciste bien y qué mejorar |
| `/error` | Traduce un error del compilador al español simple |
| `/checkpoint` | Examen oral al terminar una fase |
| `/repaso` | 3 preguntas rápidas sobre lo que ya aprendiste |
| `/terminar` | Cierra la sesión y guarda tu progreso |

También puedes hablarle normal: *"no entendí lo de los préstamos, explícamelo con otro ejemplo"*.

## 4. Si quieres la solución
Claude no te da soluciones por defecto. Si después de las pistas sigues atascado, dile: **"muéstrame la solución y explícamela línea por línea"**.

## 5. Archivos
- `CLAUDE.md`: las instrucciones del tutor (puedes ajustarlas a tu gusto).
- `PLAN.md`: el plan de 24 semanas.
- `PROGRESO.md`: tu avance (Claude lo actualiza).
- `notas.md`: tu diario de errores (lo escribes tú).
- `.claude/commands/`: los comandos de arriba.
