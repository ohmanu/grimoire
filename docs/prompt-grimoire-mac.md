Quiero tener Grimoire funcionando en este Mac, usando la misma biblioteca (base de datos y portadas) que tengo en Windows. Acabo de clonar el repo y estoy en su carpeta. Háblame en español.

## Contexto del proyecto

- Grimoire es un catálogo de libros de escritorio: Tauri 2 + React 19 + TypeScript + Vite en el frontend, Rust + SQLite (rusqlite) en el backend. La interfaz está solo en español; las etiquetas se llaman «Sigils».
- Hasta ahora solo se ha compilado en Windows, como app portable: `npm run portable` (scripts/portable.mjs) genera `release/Grimoire/Grimoire.exe` y los datos viven junto al .exe. Ese script es solo para Windows; no lo uses aquí.
- Los datos son tres cosas en una misma carpeta:
  - `grimoire.db`: SQLite en modo WAL.
  - `covers/`: portadas en WebP. En la base de datos solo se guarda el nombre del archivo, nunca rutas, así que la carpeta se puede mover entre sistemas.
  - `backups/`: copias automáticas al abrir la app si hubo cambios.
- Qué carpeta se usa lo decide `src-tauri/src/paths.rs` → `data_dir()`, en este orden:
  1. La variable de entorno `GRIMOIRE_DATA_DIR`.
  2. En debug (`npm run tauri dev`), `data/` en la raíz del repo.
  3. La carpeta del ejecutable, si se puede escribir en ella.
  4. `app_data_dir()` de Tauri.
- El esquema tiene número de versión en la propia base de datos: una app más antigua se niega a abrir una base de datos más nueva en lugar de estropearla.
- `data/`, `release/`, `*.db` y `backups/` están en `.gitignore`: mis datos no vienen con el repo. Los traigo yo aparte.

## Lo que quiero

1. **Preparar el Mac para compilar.** Comprueba qué tengo y dime qué falta, con los comandos exactos: Xcode Command Line Tools, Rust (rustup), Node LTS. No instales nada sin decírmelo antes. Luego `npm install`.
2. **Que en macOS los datos no vayan dentro del .app.** En Mac el ejecutable está en `Grimoire.app/Contents/MacOS/`, y la regla 3 de `paths.rs` guardaría ahí la biblioteca: se perdería al reemplazar la app y rompe la firma del paquete.
   - En macOS, en release, usa siempre la carpeta de datos del sistema (`~/Library/Application Support/<identificador>/`). Mantén `GRIMOIRE_DATA_DIR` como prioridad máxima.
   - En Windows todo debe seguir exactamente igual: portable, datos junto al .exe. Hazlo con `cfg!(target_os = "macos")` o equivalente y añade tests en `paths.rs`.
3. **El identificador del bundle.** `tauri.conf.json` tiene `"identifier": "com.grimoire.app"`. Tauri avisa de que acabar en `.app` choca con la extensión de los paquetes de macOS. Propónme uno nuevo (por ejemplo `com.ohmanu.grimoire`) y explícame qué carpeta de datos tendré con él antes de cambiarlo. En Windows no afecta, porque allí los datos van junto al .exe.
4. **Compilar.** Pasa `npm run check` (typecheck, tests de JS y tests de Rust), luego `npm run tauri build`. Dime dónde quedan el `.app` y el `.dmg`, y cómo lo instalo en Aplicaciones. No está firmado con cuenta de desarrollador: dime cómo abrirlo la primera vez (clic derecho → Abrir, o quitar la cuarentena con `xattr`).
5. **Traer mi biblioteca.** Copiaré a mano desde Windows la carpeta `release/Grimoire/` (con `grimoire.db`, `covers/` y `backups/`) y te diré dónde la he dejado.
   - Comprueba que no hay archivos `grimoire.db-wal` ni `grimoire.db-shm` sueltos. Si los hay, es que la app no estaba cerrada al copiar: avísame en lugar de seguir.
   - Copia `grimoire.db`, `covers/` y `backups/` a la carpeta de datos del Mac, sin borrar nada del origen.
   - Abre la app y comprueba que salen todos los libros con sus portadas.
   - Si en la carpeta de datos ya hubiera un `grimoire.db` (por ejemplo, de una primera prueba vacía), pregúntame antes de sustituirlo.
6. **Opcional; pregúntame antes de hacerlo.** Quiero valorar si puedo usar la misma biblioteca en los dos ordenadores a la vez, poniéndola en una carpeta sincronizada (iCloud Drive o Dropbox) y apuntando las dos apps ahí. Explícame los riesgos: SQLite con WAL en una carpeta sincronizada, conflictos si abro la app en los dos a la vez. Y qué haría falta para hacerlo seguro, como elegir la carpeta desde la app o avisar si la otra copia está abierta. No lo implementes sin que yo diga que sí.

## Reglas

- No cambies el comportamiento en Windows ni el formato de la base de datos. La misma `grimoire.db` tiene que abrirse en los dos sistemas.
- No uses `npm run tauri dev` con mis datos reales: en debug usa `data/` del repo, y quiero que esa carpeta quede como zona de pruebas.
- No hagas commit ni push sin preguntarme. Si lo hago, que sea en una rama y con mensajes en español, como el resto del historial.
- Si la interfaz se ve distinta en Safari/WebKit (fuentes, scroll, sonidos con Web Audio), dímelo con capturas en lugar de cambiar el diseño por tu cuenta.
