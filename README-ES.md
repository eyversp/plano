<p align="center"><img src="assets/icon.png" width="96" alt="Icono de Plano"></p>

# Plano

[Web](https://eyversp.github.io/plano/es/) · [Descargar](https://github.com/eyversp/plano/releases/latest) · [Read in English](README.md)

Plano es un editor de Markdown gratuito para Windows. Escribes en un lado y lees el documento renderizado en el otro, y puedes pasar en cualquier momento a una vista solo de lectura o solo de edición. Funciona sin conexión y solo toca los archivos que eliges.

![Vista dividida](assets/screenshots/dividido-claro-es.png)
![Buscar y reemplazar](assets/screenshots/buscar-oscuro-es.png)

## Cómo funciona

Abre un archivo con Ctrl+O, suelta un `.md` en la ventana o pasa su ruta por línea de comandos (`plano.exe notas.md`). La vista previa se actualiza mientras escribes. No se escribe nada en disco hasta que guardas, y Plano pregunta antes de descartar cambios sin guardar, también al cerrar la ventana.

## Funciones

- Vistas Leer, Dividido y Editar (Ctrl+E alterna entre ellas).
- Buscar y reemplazar con distinción opcional de mayúsculas, F3 y Mayús+F3 para moverte entre coincidencias.
- Botones y atajos de formato para negrita, cursiva, enlaces, títulos, listas, citas y código.
- Exportación a una página HTML independiente. El HTML crudo dentro del Markdown se escapa, así que un archivo ajeno no puede ejecutar código en la página exportada.
- Palabras, caracteres, líneas y tiempo de lectura estimado en la barra de estado.
- Diez documentos recientes, arrastrar y soltar y saltos de línea conservados. Los archivos que no son UTF-8 se abren como Latin-1 y se guardan en UTF-8.
- Español e inglés, tema claro y oscuro.

Atajos: Ctrl+O abrir, Ctrl+S guardar, Ctrl+Mayús+S guardar como, Ctrl+N nuevo, Ctrl+F buscar, Ctrl+E cambiar de vista, Ctrl+Mayús+E exportar a HTML, Ctrl+B / I / K negrita / cursiva / enlace, Ctrl+1 a 3 títulos (Ctrl+0 los quita), Ctrl+Mayús+L lista.

## Por qué Plano

[Typora](https://support.typora.io/purchase) es un editor muy cuidado, pero es de pago después de 15 días de prueba. El Bloc de notas de Windows 11 [ya admite formato Markdown básico](https://blogs.windows.com/windows-insider/2025/05/30/text-formatting-in-notepad-begin-rolling-out-to-windows-insiders/) y alterna entre una vista con formato y otra de sintaxis. Plano es gratuito y de código abierto, y muestra el texto y el resultado renderizado lado a lado. La comparativa está en la [web](https://eyversp.github.io/plano/es/#why).

## Privacidad y datos

Plano nunca se conecta a internet. Los ajustes y la lista de recientes se guardan en `%APPDATA%\plano\ajustes.json`. Tus documentos solo se escriben cuando guardas.

## Ejecutar en local

Descarga el zip de la [última versión](https://github.com/eyversp/plano/releases/latest), descomprímelo y abre `plano.exe`. Para compilar desde el código, ejecuta `start.bat` o `cargo run --release` (Rust estable).

## Compilar y probar

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Licencia

MIT. Consulta [LICENSE](LICENSE).
