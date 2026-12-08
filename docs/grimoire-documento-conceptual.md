# Grimoire — Documento conceptual

> Catálogo personal de libros para escritorio. Local, portable y sin conexión: un solo `.exe` y tus datos en la misma carpeta.

---

## 1. Finalidad

Grimoire nace para tener **la biblioteca de casa catalogada en un sitio propio**, sin cuentas, sin nube y sin depender de ningún servicio externo.

Qué problema resuelve:

- Saber **qué libros tengo, dónde están** (estantería, habitación…) y **en qué estado** (pendiente, leyendo, leído).
- Recordar **a quién he prestado un libro** y desde cuándo.
- **Encontrar al instante** cualquier libro por título, autor, sinopsis o por mis propias etiquetas.
- Conservar la información con **calidad de ficha bibliográfica**: edición, editorial, ISBN, páginas, serie, portada, sinopsis y notas.

Principios:

- **Tus datos son tuyos.** Todo vive en una base de datos SQLite junto al ejecutable; se puede copiar a un USB y seguir funcionando.
- **Rápido siempre.** Probado con 5.000 libros: las búsquedas tardan entre 3 y 31 ms.
- **Nunca perder nada.** Papelera, deshacer, copias de seguridad automáticas y validación estricta.
- **Bonito sin estorbar.** Una estética con carácter, pero la interfaz es limpia y el «lore» queda en los detalles.

---

## 2. Concepto y nombre

El nombre y el tono vienen de **Vagrant Story** (Square, 2000) y su ciudad maldita, **Lea Monde**:

- **Grimoire**: en el juego, los grimorios son los libros de magia que se coleccionan. Aquí, tu colección de libros.
- **Sigils**: las etiquetas se llaman *sigils*, como los sellos que abren puertas en Lea Monde. Cada sigil «abre» una parte de la biblioteca.
- **Punto de guardado**: crear un libro suena como guardar partida.
- **Emblema**: los estados vacíos muestran una cruz ceremonial dentro de un anillo, inspirada en la iconografía del juego.

El guiño está ahí para quien lo reconozca; para el resto, es simplemente una app elegante con aire de manuscrito antiguo.

---

## 3. Características

### Catálogo

- Ficha completa por libro: título, subtítulo, **varios autores con orden**, categoría, **serie y número**, editorial, año, ISBN, idioma, páginas, formato (físico / ebook / audio), estado, valoración de 1 a 5, ubicación, sinopsis, notas y portada.
- **Préstamos**: «prestado a…» con fecha; sección propia en la barra lateral.
- **Sinopsis breve por diseño**: máximo 5 líneas y 600 caracteres, para que sea un resumen y no un texto de contraportada.
- **ISBN validado** (10 o 13 cifras con dígito de control correcto).

### Alta y edición

- Formulario con **validación en vivo** (la del backend es la que manda).
- Autores, categorías y series con **autocompletado**; si no existen, se crean al escribirlos.
- Sigils: se escriben y se pulsa **Enter**.
- Portada: **arrastrar una imagen** o elegir archivo. Se reduce a 600×900 y se guarda en WebP.
- `Ctrl+Enter` guarda; aviso si cierras con cambios sin guardar.

### Búsqueda y filtros

- Búsqueda de texto completo (título, subtítulo, autores, serie y sinopsis), **insensible a mayúsculas y acentos**.
- Filtros por categoría, autor, serie, editorial, idioma, formato, año (rango) y valoración.
- **Sigils combinables** en modo «todos» (Y) o «alguno» (O). Cada sigil muestra cuántos libros quedarían y los que darían cero se atenúan.
- Ordenación por título, autor, año, fecha de alta o valoración.
- Los filtros **se recuerdan entre sesiones**.
- Vista de **lista** o de **rejilla de portadas**.

### Organización

- Secciones: Todos, Leyendo, Pendientes, Leídos, Prestados y Papelera, con recuento.
- **Gestionar sigils y categorías**: renombrar, fusionar (renombrar a un nombre existente los une) y borrar.
- **Papelera** con restaurar y vaciar; al borrar, un aviso con **Deshacer**.

### Datos y seguridad

- **Exportar** a JSON (copia completa) o CSV (para Excel).
- **Importar** JSON o CSV de otras apps: cabeceras en español o inglés, separador `,` o `;`, omite duplicados y explica fila a fila lo que no entra.
- **Copia de seguridad automática** al abrir, solo si hubo cambios; se guardan las 10 últimas, cada una con la base de datos y las portadas.
- Comprobación de integridad al abrir. Si la base de datos no abre, la app arranca igual y explica cómo restaurar una copia.

### Atajos

| Atajo | Acción |
| --- | --- |
| `Ctrl+K` | Buscar |
| `Ctrl+N` | Libro nuevo |
| `Ctrl+Enter` | Guardar el libro |
| `Esc` | Borrar la búsqueda / cerrar |

---

## 4. Arquitectura

### Visión general

Grimoire es una aplicación **Tauri 2**: una interfaz web (React) dentro de una ventana nativa de Windows (WebView2), con un núcleo en **Rust** que gestiona los datos.

```
┌──────────────────────────────────────────────┐
│  Interfaz · React 19 + TypeScript            │
│  componentes, filtros, formulario, portadas  │
└───────────────────┬──────────────────────────┘
                    │  comandos Tauri (invoke)
┌───────────────────▼──────────────────────────┐
│  Núcleo · Rust                               │
│  validación · repositorio · búsqueda ·       │
│  portadas · importar/exportar · copias       │
└───────────────────┬──────────────────────────┘
                    │
┌───────────────────▼──────────────────────────┐
│  Disco, junto al .exe                        │
│  grimoire.db (SQLite) · covers/ · backups/   │
└──────────────────────────────────────────────┘
```

### Stack

| Capa | Tecnología |
| --- | --- |
| Escritorio | Tauri 2 sobre WebView2 (incluido en Windows 10/11) |
| Interfaz | React 19, TypeScript, Vite, CSS Modules |
| Componentes base | Base UI (accesibles, sin estilos), Lucide (iconos), Sonner (avisos) |
| Tipografía | Inter Variable (interfaz) y Literata Variable (libros) |
| Núcleo | Rust: rusqlite, serde, csv, unicode-normalization |
| Base de datos | SQLite en modo WAL, tablas `STRICT`, índice de texto completo FTS5 |
| Tests | Vitest (frontend) y `cargo test` (Rust) |

### Módulos del núcleo (Rust)

| Módulo | Responsabilidad |
| --- | --- |
| `commands` | Puerta de entrada: los 20 comandos que llama la interfaz |
| `repo` | Altas, ediciones, papelera, purgado y diccionarios |
| `search` | Búsqueda FTS5, filtros, recuentos por sigil y estadísticas |
| `validate` | Reglas de negocio (ISBN, límites, sinopsis, fechas) |
| `normalize` | Claves sin mayúsculas ni acentos (la ñ sí cuenta) |
| `covers` | Guardar y borrar portadas en `covers/` |
| `transfer` | Importar y exportar JSON y CSV |
| `db` | Apertura, migraciones versionadas, integridad y copias de seguridad |
| `paths` | Dónde viven los datos (junto al `.exe` o en `%APPDATA%`) |

### Modelo de datos

- **`books`**: la ficha del libro, con fechas de alta, edición y borrado (`deleted_at` = en la papelera).
- **Diccionarios** `authors`, `categories`, `series`, `sigils`: guardan el nombre tal como se escribió y una **clave normalizada única**, para que «Fantasía» y «fantasia» sean el mismo sigil.
- **Relaciones** `book_authors` (con posición) y `book_sigils`.
- **`books_fts`**: índice de texto completo que ignora acentos.
- **`meta.revision`**: un contador que sube con cada cambio; las copias de seguridad lo usan para no duplicar copias idénticas.

### Decisiones clave

- **La validación vive en el backend.** El formulario avisa mientras escribes, pero quien decide es Rust; cada guardado va en una transacción.
- **Portable por defecto.** Los datos van junto al ejecutable; si esa carpeta no admite escritura, a `%APPDATA%\com.ohmanu.grimoire`.
- **Seguridad de la interfaz.** La interfaz solo puede leer archivos de la carpeta de portadas.
- **Copias baratas.** Las copias de seguridad usan enlaces duros para las portadas: no ocupan espacio extra.
- **No abrir lo que no entiende.** La app se niega a abrir una base de datos de una versión más nueva.
- **Ligera.** El ejecutable portable pesa unos 11 MB.

---

## 5. Imagen de diseño

### La idea

**Un manuscrito iluminado con alma de videojuego.** Pergamino, tinta sepia y un único acento rojo vino, inspirado en las acuarelas de Vagrant Story: ocres, tierras y un verde azulado apagado, siempre muy por debajo del texto.

La regla de oro: **la estética nunca compite con los libros.** Las portadas son las protagonistas; la interfaz es el papel sobre el que descansan.

### Paleta

La app sigue el tema claro u oscuro de Windows automáticamente.

**Modo claro — pergamino**

| Uso | Color | Hex |
| --- | --- | --- |
| Fondo | Pergamino | `#f3ead6` |
| Superficies | Papel claro | `#fffaf0` |
| Bordes | Cartón | `#dccdb0` |
| Texto | Tinta sepia | `#2b2118` |
| Texto secundario | Sepia lavado | `#6b5a48` |
| Acento | Rojo vino de Lea Monde | `#8e1f33` |

**Modo oscuro — tinta parda** (nunca negro puro)

| Uso | Color | Hex |
| --- | --- | --- |
| Fondo | Tinta parda | `#1b1612` |
| Superficies | Cuero oscuro | `#241d17` |
| Texto | Hueso | `#efe6d6` |
| Acento | Vino claro | `#d9667a` |

**Estados de lectura**: pendiente en gris piedra, leyendo en ámbar y leído en verde musgo.

### Textura

- **Grano de papel** generado por código (ruido fractal en SVG), sin imágenes.
- **Manchas de acuarela** muy tenues: ocre arriba a la derecha y verde azulado abajo a la izquierda.
- La barra lateral lleva un velo ligeramente más oscuro, como el borde de una página manoseada.

### Tipografía

| Fuente | Uso | Por qué |
| --- | --- | --- |
| **Literata** (serif) | Títulos de libros, encabezados, nombre de la app | Es una fuente diseñada para leer libros; da el tono editorial |
| **Inter** (sans) | Toda la interfaz: botones, filtros, metadatos | Neutra y muy legible en tamaños pequeños |

Los encabezados de sección van en versalitas pequeñas y espaciadas, como los rótulos de un índice.

### Portadas y lomos

- Cada portada se muestra **con su forma real**, sin recortes ni bandas, apoyada abajo **como un libro en una estantería**.
- Esquinas asimétricas (más redondeadas a la derecha), como un libro de verdad con su lomo a la izquierda.
- **Libro sin portada**: se dibuja un **lomo de tela** con el título en Literata y el autor en versalitas, con una franja oscura y un brillo suave a la izquierda, como tela sobre cartón.
- El color de la encuadernación sale del propio título, así que **cada libro conserva siempre el suyo**: vino, azul marino, verde botella, ocre, pizarra, ciruela o verde azulado.

### Iconografía

- **Logo**: un libro de cuero en **pixel art** de 32 px, mostrado sin suavizar.
- **Sigils**: un pequeño rombo de color acento delante de cada etiqueta, como un sello de lacre.
- **Emblema de los estados vacíos**: una cruz de aspa ceremonial (punta de lanza, tridentes, rombo central) dentro de un anillo con marcas, dibujada a línea en un solo color.
- Iconos de interfaz de Lucide, de trazo fino, para no competir con lo anterior.

### Sonido

Sonidos **generados en tiempo real** con Web Audio, sin archivos, con eco de cripta:

- **Libro creado**: un zumbido grave que se abre en destellos de campana, como un punto de guardado.
- **Sigil añadido**: una gota de maná, una nota breve que sube.

Se pueden silenciar desde el menú «⋯».

### Movimiento

Basado en la filosofía de diseño de interfaces de **Emil Kowalski**: cada animación tiene que tener un motivo.

- **Curvas propias**, más enérgicas que las de serie: `cubic-bezier(0.23, 1, 0.32, 1)` para entrar.
- **Rápido**: los diálogos entran en 200 ms y **salen siempre más rápido** (150 ms).
- **Nada aparece de la nada**: los diálogos escalan desde el 96 %, no desde cero.
- **Los botones responden** al pulsarlos, encogiendo un 3 %.
- **Lo que se usa mucho no se anima**: la navegación lateral y los hovers solo cambian de color, y las acciones de teclado nunca tienen animación.
- **Respeta el movimiento reducido** del sistema: se mantienen los fundidos y desaparecen escalas y desplazamientos.

### Detalles que no se ven (pero se notan)

- El texto de la interfaz no se selecciona por accidente, como en una app nativa.
- Las cifras de los recuentos usan números tabulares para que no bailen.
- Las etiquetas ceden antes que el título cuando falta sitio.
- Barras de desplazamiento finas, a juego con el papel.
- Todo el foco de teclado es visible, con un contorno en el color acento.

---

## 6. Estado

Versión **0.1.0**, completa en sus seis fases: datos, sistema de diseño, alta y edición, buscador, robustez y empaquetado. Solo para Windows y solo en castellano.

**Ideas para el futuro**

- Selector de tema manual (claro / oscuro / sistema).
- Búsqueda de datos y portada por ISBN.
- Estadísticas de lectura por año.
