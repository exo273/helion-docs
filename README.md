# Meridian Docs

[Hoja de ruta y pruebas por versión](ROADMAP.md) · [Compatibilidad con Word](#compatibilidad-con-word)

Procesador de textos local para Linux. La primera versión usa la cinta compacta, las miniaturas y los temas de Meridian Slides. El editor, la composición de páginas, los archivos DOCX y el instalador están escritos en Rust. La interfaz usa GTK4 y libadwaita. Pango mide las líneas y Cairo dibuja las páginas y el PDF.

![Documento de ejemplo en Meridian Docs](editor.png)

## Empezar

Abre **Archivo → Bienvenida** para experimentar con una copia de la [guía editable](Bienvenida.docx). En **Disposición → Papel** elige un formato. **Personalizar** permite introducir el ancho, el alto y los cuatro márgenes en milímetros. Las medidas son comunes a todas las páginas.

![Selector de papel](papel.png)

| Papel | Medidas en mm |
| --- | --- |
| A4 | 210 × 297 |
| Carta · Letter | 215,9 × 279,4 |
| Legal | 215,9 × 355,6 |
| Oficio | 215,9 × 330,2 |
| A3 | 297 × 420 |
| A5 | 148 × 210 |
| B5 ISO | 176 × 250 |
| Tabloide | 279,4 × 431,8 |
| Ejecutivo | 184,15 × 266,7 |

Cuando un párrafo llega al margen inferior, continúa en la siguiente página. El cambio de zoom conserva los saltos. Pulsa **Ctrl+Intro** para iniciar un párrafo en otra página o **Mayús+Intro** para saltar de línea. Las miniaturas permiten desplazarse entre hojas.

## Edición

- **Inicio y Formato** incluyen fuentes, tamaño, color, resaltado, negrita, cursiva, tachado, subrayado, tres niveles de títulos, alineación, viñetas y numeración.
- **Insertar** añade imágenes, fechas, símbolos, tablas, encabezado, pie y número de página. Usa Tab y Mayús+Tab para recorrer las celdas. En **Tabla** puedes añadir filas o columnas y convertir las celdas en texto tabulado.
- **Disposición** permite ajustar también la orientación, las sangrías y el interlineado.
- **Revisar** cuenta palabras y ofrece búsqueda y reemplazo con distinción de mayúsculas. Se puede deshacer el reemplazo global.
- **Vista** controla las miniaturas, el zoom y la apariencia clara, oscura o del sistema. El papel conserva su fondo blanco.
- **Archivo** abre DOCX, guarda documentos, exporta PDF e imprime. **Recuperar** permite abrir los borradores guardados cada ocho segundos en el directorio de datos de la aplicación, de forma predeterminada en `~/.local/share/meridian-docs/recovery/`. Al guardar o descartar se elimina la copia temporal de la sesión.

### Teclado

| Acción | Teclas |
| --- | --- |
| Ayuda | F1 |
| Nuevo, abrir, guardar | Ctrl+N, Ctrl+O, Ctrl+S |
| Guardar como | F12 o Ctrl+Mayús+S |
| Buscar y reemplazar | Ctrl+F o Ctrl+H |
| Seleccionar todo, copiar, cortar, pegar | Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V |
| Deshacer y rehacer | Ctrl+Z, Ctrl+Y |
| Negrita, cursiva y subrayado | Ctrl+B, Ctrl+I, Ctrl+U |
| Izquierda, centro, derecha, justificar | Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J |
| Interlineado sencillo, 1,5 o doble | Ctrl+1, Ctrl+5, Ctrl+2 |
| Imprimir | Ctrl+P |
| Acercar o alejar | Ctrl+rueda |

## Compatibilidad con Word

El formato editable es DOCX. Al abrir un archivo existente, el primer guardado solicita una copia con otro nombre para preservar el original. Los siguientes guardados de esa ventana actualizan la copia. Los formatos binarios DOC y los archivos cifrados quedan fuera de esta versión.

El lector admite un subconjunto de WordprocessingML. Los documentos con múltiples secciones se componen con la primera configuración de papel. Las tablas usan columnas iguales. Las imágenes se tratan como bloques, con una imagen por párrafo. Los objetos flotantes, estilos complejos, hipervínculos, listas multinivel, campos avanzados, notas al pie, comentarios y revisiones pueden simplificarse o perderse. Comprueba el contenido antes de compartirlo. Para conservar la composición visible usa **Exportar PDF**. Word puede ajustar líneas y páginas de otro modo, especialmente cuando sustituye fuentes.

Se ha comprobado el intercambio con LibreOffice Writer. Falta la verificación directa en Microsoft Word de escritorio. LibreOffice no se necesita para ejecutar la aplicación.

## Instalación

En Linux x86-64 con las bibliotecas de GTK4 y libadwaita, descomprime el paquete nativo y ejecuta `./meridian-docs --install` en la carpeta MeridianDocs. Instala el ejecutable en `~/.local/bin` y registra el lanzador en el directorio de aplicaciones del usuario. El instalador utiliza el icono azul del conjunto Meridian.

El paquete Flatpak necesita GNOME Platform 51. Instálalo con `flatpak install --user ./Meridian-Docs-0.1.0-Linux-x86_64.flatpak`. Su identificador es `io.github.exo273.MeridianDocs`.

## Compilación y pruebas

Se necesitan Rust estable con soporte de la edición 2024, Cargo, pkg-config, GTK 4.12 o posterior, libadwaita 1.5 o posterior, Cairo y Pango. Se recomienda instalar Liberation Serif y Liberation Sans.

```sh
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked -- Bienvenida.docx
```

Para las pruebas de intercambio, vuelve a guardar Bienvenida.docx desde Writer en otro directorio y pasa su ruta con la variable EXTERNAL_DOCX. La variable DOCS_FIXTURES permite escribir pares de archivos DOCX y PDF de prueba en un directorio existente.
