#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logica;

use std::ops::Range;
use std::path::{Path, PathBuf};

use comun::{Aviso, Idioma, Marca, Paleta, eframe, egui};
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{Color32, FontId, Key, KeyboardShortcut, Modifiers, RichText, TextStyle};
use egui_commonmark::{CommonMarkCache, CommonMarkScrollOptions, CommonMarkViewer};
use serde::{Deserialize, Serialize};

const MARCA: Marca = Marca { nombre: "Plano", id: "plano", acento_claro: "#1d1d1f", acento_oscuro: "#f5f5f7", icono_png: include_bytes!("../assets/icon.png") };
const MAX_RECIENTES: usize = 10;

/// Códigos Phosphor (verificados en _comun/fuentes/Phosphor.ttf).
mod ico {
    pub const NUEVO: char = '\u{E236}';
    pub const ABRIR: char = '\u{E256}';
    pub const RECIENTES: char = '\u{E1A0}';
    pub const HTML: char = '\u{EB38}';
    pub const NEGRITA: char = '\u{E5BE}';
    pub const CURSIVA: char = '\u{E5C0}';
    pub const TITULO: char = '\u{E6BA}';
    pub const LISTA: char = '\u{E2F2}';
    pub const NUMEROS: char = '\u{E2F6}';
    pub const CITA: char = '\u{E660}';
    pub const CODIGO: char = '\u{E1BC}';
    pub const ENLACE: char = '\u{E2E2}';
    pub const ARRIBA: char = '\u{E08E}';
    pub const ABAJO: char = '\u{E03E}';
    pub const ARCHIVO: char = '\u{E23A}';
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
enum Vista {
    Leer,
    #[default]
    Dividido,
    Editar,
}

#[derive(Default, Serialize, Deserialize)]
struct Ajustes {
    idioma: Option<Idioma>,
    recientes: Vec<PathBuf>,
    vista: Vista,
}

#[derive(Clone, PartialEq)]
enum Accion {
    Nuevo,
    Abrir(Option<PathBuf>),
    Cerrar,
}

#[derive(Clone, Copy)]
enum Formato {
    Negrita,
    Cursiva,
    Codigo,
    Titulo(usize),
    Lista,
    Numerada,
    Cita,
    Enlace,
}

#[derive(Default)]
struct Busqueda {
    abierto: bool,
    q: String,
    por: String,
    mayus: bool,
    /// Coincidencias en caracteres y en bytes (mismo orden).
    car: Vec<Range<usize>>,
    byt: Vec<Range<usize>>,
    actual: usize,
    firma: (u64, String, bool),
    enfocar: bool,
    saltar: bool,
}

struct App {
    idioma: Idioma,
    aj: Ajustes,
    texto: String,
    ruta: Option<PathBuf>,
    crlf: bool,
    sucio: bool,
    rev: u64,
    stats: logica::Stats,
    stats_rev: u64,
    cache: CommonMarkCache,
    aviso: Aviso,
    pendiente: Option<Accion>,
    puede_cerrar: bool,
    bus: Busqueda,
    editor_id: egui::Id,
    titulo: String,
}

const MUESTRA_EN: &str = "# Welcome to Markdown\n\nWrite on the left, read the result on the right.\n\n## Quick tour\n\n- **Bold** with `Ctrl+B`, *italic* with `Ctrl+I`\n- Headings with `Ctrl+1` to `Ctrl+3`, links with `Ctrl+K`\n- Open files with `Ctrl+O`, or drop a `.md` on the window\n\n> Your changes are only written when you press `Ctrl+S`.\n\n```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n\n| Shortcut | Action |\n|----------|--------|\n| Ctrl+F   | Find and replace |\n| Ctrl+E   | Switch view |\n\n- [x] Open a file\n- [ ] Start writing\n";
const MUESTRA_ES: &str = "# Bienvenido a Markdown\n\nEscribe a la izquierda y lee el resultado a la derecha.\n\n## Un vistazo\n\n- **Negrita** con `Ctrl+B`, *cursiva* con `Ctrl+I`\n- Títulos con `Ctrl+1` a `Ctrl+3`, enlaces con `Ctrl+K`\n- Abre archivos con `Ctrl+O` o suelta un `.md` en la ventana\n\n> Tus cambios solo se escriben cuando pulsas `Ctrl+S`.\n\n```rust\nfn main() {\n    println!(\"hola\");\n}\n```\n\n| Atajo  | Acción |\n|--------|--------|\n| Ctrl+F | Buscar y reemplazar |\n| Ctrl+E | Cambiar de vista |\n\n- [x] Abrir un archivo\n- [ ] Empezar a escribir\n";

fn atajo(m: Modifiers, k: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(m, k)
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let captura = comun::captura_activa();
        let aj: Ajustes = if captura { Ajustes::default() } else { comun::cargar(MARCA.id, "ajustes.json") };
        let idioma = if captura { comun::idioma_inicial() } else { aj.idioma.unwrap_or_else(comun::idioma_inicial) };
        let mut app = Self {
            idioma,
            texto: idioma.t(MUESTRA_EN, MUESTRA_ES).to_string(),
            aj,
            ruta: None,
            crlf: false,
            sucio: false,
            rev: 1,
            stats: Default::default(),
            stats_rev: 0,
            cache: CommonMarkCache::default(),
            aviso: Aviso::default(),
            pendiente: None,
            puede_cerrar: false,
            bus: Busqueda::default(),
            editor_id: egui::Id::unique("editor-fuente"),
            titulo: String::new(),
        };
        match comun::vista_captura().as_deref() {
            Some("leer") => app.aj.vista = Vista::Leer,
            Some("editar") => app.aj.vista = Vista::Editar,
            Some("buscar") => {
                app.bus.abierto = true;
                app.bus.q = idioma.t("write", "escribe").into();
            }
            Some("confirmar") => {
                app.sucio = true;
                app.pendiente = Some(Accion::Nuevo);
            }
            Some("vacio") => app.texto.clear(),
            _ => {}
        }
        if !captura && let Some(p) = std::env::args_os().nth(1) {
            app.abrir_ruta(Path::new(&p));
        }
        app
    }

    fn t<'a>(&self, en: &'a str, es: &'a str) -> &'a str {
        self.idioma.t(en, es)
    }

    fn nombre(&self) -> String {
        match &self.ruta {
            Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            None => self.t("Untitled.md", "Sin título.md").to_string(),
        }
    }

    fn guardar_ajustes(&self) {
        let _ = comun::guardar(MARCA.id, "ajustes.json", &self.aj);
    }

    fn cambiado(&mut self) {
        self.sucio = true;
        self.rev += 1;
    }

    // ---- Archivos ----

    fn abrir_ruta(&mut self, p: &Path) {
        match std::fs::read(p) {
            Ok(b) => {
                let l = logica::leer_bytes(&b);
                self.texto = l.texto;
                self.crlf = l.crlf;
                self.ruta = Some(p.to_path_buf());
                self.sucio = false;
                self.rev += 1;
                self.bus.firma.0 = 0;
                logica::push_reciente(&mut self.aj.recientes, p, MAX_RECIENTES);
                self.guardar_ajustes();
                if l.latin1 {
                    self.aviso.ok(self.t("Opened as Latin-1 (it was not UTF-8); it will be saved as UTF-8.", "Abierto como Latin-1 (no era UTF-8); se guardará como UTF-8."));
                } else {
                    self.aviso.ok(self.t("Opened", "Abierto"));
                }
            }
            Err(e) => {
                self.aj.recientes.retain(|r| r != p);
                self.guardar_ajustes();
                let msg = format!("{} {e}", self.t("Could not open the file:", "No se pudo abrir el archivo:"));
                self.aviso.error(msg);
            }
        }
    }

    fn dialogo_abrir(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("Markdown", &["md", "markdown", "txt"]).add_filter(self.t("All files", "Todos"), &["*"]);
        if let Some(dir) = self.ruta.as_deref().and_then(Path::parent) {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.abrir_ruta(&p);
        }
    }

    fn escribir(&mut self, p: &Path) -> bool {
        let datos = logica::escribir_texto(&self.texto, self.crlf);
        let tmp = p.with_extension("md.tmp");
        let r = std::fs::write(&tmp, datos).and_then(|_| std::fs::rename(&tmp, p));
        match r {
            Ok(()) => {
                self.ruta = Some(p.to_path_buf());
                self.sucio = false;
                logica::push_reciente(&mut self.aj.recientes, p, MAX_RECIENTES);
                self.guardar_ajustes();
                self.aviso.ok(self.t("Saved", "Guardado"));
                true
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                let msg = format!("{} {e}", self.t("Could not save:", "No se pudo guardar:"));
                self.aviso.error(msg);
                false
            }
        }
    }

    fn guardar(&mut self) -> bool {
        match self.ruta.clone() {
            Some(p) => self.escribir(&p),
            None => self.guardar_como(),
        }
    }

    fn guardar_como(&mut self) -> bool {
        let nombre = self.nombre();
        let mut d = rfd::FileDialog::new().add_filter("Markdown", &["md"]).set_file_name(nombre);
        if let Some(dir) = self.ruta.as_deref().and_then(Path::parent) {
            d = d.set_directory(dir);
        }
        let Some(mut p) = d.save_file() else { return false };
        if p.extension().is_none() {
            p.set_extension("md");
        }
        self.escribir(&p)
    }

    fn exportar_html(&mut self) {
        let base = self.ruta.as_deref().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
        let mut d = rfd::FileDialog::new().add_filter("HTML", &["html"]).set_file_name(format!("{base}.html"));
        if let Some(dir) = self.ruta.as_deref().and_then(Path::parent) {
            d = d.set_directory(dir);
        }
        let Some(mut p) = d.save_file() else { return };
        if p.extension().is_none() {
            p.set_extension("html");
        }
        match std::fs::write(&p, logica::a_html(&self.texto, &base)) {
            Ok(()) => self.aviso.ok(format!("{} {}", self.t("Exported", "Exportado"), p.display())),
            Err(e) => self.aviso.error(format!("{} {e}", self.t("Could not export:", "No se pudo exportar:"))),
        }
    }

    /// Pide confirmación si hay cambios sin guardar; si no, ejecuta ya.
    fn pedir(&mut self, ctx: &egui::Context, a: Accion) {
        if self.sucio {
            self.pendiente = Some(a);
        } else {
            self.ejecutar(ctx, a);
        }
    }

    fn ejecutar(&mut self, ctx: &egui::Context, a: Accion) {
        match a {
            Accion::Nuevo => {
                self.texto.clear();
                self.ruta = None;
                self.crlf = false;
                self.sucio = false;
                self.rev += 1;
            }
            Accion::Abrir(Some(p)) => self.abrir_ruta(&p),
            Accion::Abrir(None) => self.dialogo_abrir(),
            Accion::Cerrar => {
                self.puede_cerrar = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    // ---- Edición ----

    fn seleccion(&self, ctx: &egui::Context) -> Range<usize> {
        let n = self.texto.chars().count();
        egui::TextEdit::load_state(ctx, self.editor_id)
            .and_then(|s| s.cursor.char_range())
            .map(|r| {
                let [a, b] = r.sorted_cursors();
                a.index.0.min(n)..b.index.0.min(n)
            })
            .unwrap_or(n..n)
    }

    fn poner(&mut self, ctx: &egui::Context, texto: String, sel: Range<usize>) {
        self.texto = texto;
        self.cambiado();
        let mut st = egui::TextEdit::load_state(ctx, self.editor_id).unwrap_or_default();
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(sel.start), CCursor::new(sel.end))));
        egui::TextEdit::store_state(ctx, self.editor_id, st);
        ctx.memory_mut(|m| m.request_focus(self.editor_id));
    }

    fn formato(&mut self, ctx: &egui::Context, f: Formato) {
        if self.aj.vista == Vista::Leer {
            return;
        }
        let sel = self.seleccion(ctx);
        let (t, s) = match f {
            Formato::Negrita => logica::envolver(&self.texto, sel, "**"),
            Formato::Cursiva => logica::envolver(&self.texto, sel, "*"),
            Formato::Codigo => logica::envolver(&self.texto, sel, "`"),
            Formato::Titulo(n) => logica::titulo(&self.texto, sel.start, n),
            Formato::Lista => logica::prefijo_lineas(&self.texto, sel, "- ", false),
            Formato::Numerada => logica::prefijo_lineas(&self.texto, sel, "", true),
            Formato::Cita => logica::prefijo_lineas(&self.texto, sel, "> ", false),
            Formato::Enlace => logica::enlace(&self.texto, sel),
        };
        self.poner(ctx, t, s);
    }

    // ---- Búsqueda ----

    fn abrir_busqueda(&mut self, ctx: &egui::Context) {
        let sel = self.seleccion(ctx);
        if !sel.is_empty() && sel.len() < 80 {
            let s: String = self.texto.chars().skip(sel.start).take(sel.len()).collect();
            if !s.contains('\n') {
                self.bus.q = s;
            }
        }
        self.bus.abierto = true;
        self.bus.enfocar = true;
        if self.aj.vista == Vista::Leer {
            self.aj.vista = Vista::Dividido;
        }
    }

    fn refrescar_busqueda(&mut self) {
        let b = &mut self.bus;
        if !b.abierto {
            return;
        }
        let firma = (self.rev, b.q.clone(), b.mayus);
        if firma == b.firma {
            return;
        }
        let consulta_nueva = firma.1 != b.firma.1;
        b.firma = firma;
        b.car = logica::buscar(&self.texto, &b.q, b.mayus);
        b.byt = b.car.iter().map(|r| logica::char_a_byte(&self.texto, r.start)..logica::char_a_byte(&self.texto, r.end)).collect();
        if b.actual >= b.car.len() {
            b.actual = 0;
        }
        if consulta_nueva {
            b.actual = 0;
            b.saltar = true;
        }
    }

    fn mover_busqueda(&mut self, delta: isize) {
        let n = self.bus.car.len();
        if n > 0 {
            self.bus.actual = (self.bus.actual as isize + delta).rem_euclid(n as isize) as usize;
            self.bus.saltar = true;
        }
    }

    fn reemplazar(&mut self, todo: bool) {
        if self.bus.car.is_empty() {
            return;
        }
        let rangos: Vec<Range<usize>> = if todo { self.bus.car.clone() } else { vec![self.bus.car[self.bus.actual].clone()] };
        self.texto = logica::reemplazar(&self.texto, &rangos, &self.bus.por);
        self.cambiado();
        self.aviso.ok(format!("{} {}", rangos.len(), self.t("replaced", "reemplazos")));
    }

    // ---- Interfaz ----

    fn atajos(&mut self, ctx: &egui::Context) {
        let c = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let usa = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_shortcut(&atajo(m, k)));
        if usa(cs, Key::S) {
            self.guardar_como();
        } else if usa(c, Key::S) {
            self.guardar();
        }
        if usa(cs, Key::E) {
            self.exportar_html();
        }
        if usa(c, Key::N) {
            self.pedir(ctx, Accion::Nuevo);
        }
        if usa(c, Key::O) {
            self.pedir(ctx, Accion::Abrir(None));
        }
        if usa(c, Key::F) {
            self.abrir_busqueda(ctx);
        }
        if usa(c, Key::E) {
            self.aj.vista = match self.aj.vista {
                Vista::Dividido => Vista::Leer,
                Vista::Leer => Vista::Editar,
                Vista::Editar => Vista::Dividido,
            };
            self.guardar_ajustes();
        }
        if self.bus.abierto {
            if usa(Modifiers::NONE, Key::F3) {
                self.mover_busqueda(1);
            }
            if usa(Modifiers::SHIFT, Key::F3) {
                self.mover_busqueda(-1);
            }
            if usa(Modifiers::NONE, Key::Escape) {
                self.bus.abierto = false;
            }
        }
        for (m, k, f) in [
            (c, Key::B, Formato::Negrita),
            (c, Key::I, Formato::Cursiva),
            (c, Key::K, Formato::Enlace),
            (c, Key::Num0, Formato::Titulo(0)),
            (c, Key::Num1, Formato::Titulo(1)),
            (c, Key::Num2, Formato::Titulo(2)),
            (c, Key::Num3, Formato::Titulo(3)),
            (cs, Key::L, Formato::Lista),
        ] {
            if usa(m, k) {
                self.formato(ctx, f);
            }
        }
    }

    fn barra(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let p = Paleta::actual(&ctx);
        let i = self.idioma;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.idioma.selector(ui) {
                    self.aj.idioma = Some(self.idioma);
                    self.guardar_ajustes();
                }
                if ui.add(egui::Button::new(comun::icono(comun::ic::BUSCAR, 17.0)).selected(self.bus.abierto).min_size(egui::vec2(34.0, 32.0))).on_hover_text(i.t("Find (Ctrl+F)", "Buscar (Ctrl+F)")).clicked() {
                    if self.bus.abierto {
                        self.bus.abierto = false;
                    } else {
                        self.abrir_busqueda(&ctx);
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(comun::icono(ico::ARCHIVO, 18.0).color(p.texto2));
                    ui.add(egui::Label::new(RichText::new(self.nombre()).strong()).truncate());
                    if self.sucio {
                        ui.label(RichText::new(i.t("Edited", "Editado")).small().color(p.aviso));
                    }
                });
            });
        });
        ui.horizontal_wrapped(|ui| {
            if boton_ico(ui, ico::NUEVO, i.t("New (Ctrl+N)", "Nuevo (Ctrl+N)")).clicked() {
                self.pedir(&ctx, Accion::Nuevo);
            }
            if boton_ico(ui, ico::ABRIR, i.t("Open (Ctrl+O)", "Abrir (Ctrl+O)")).clicked() {
                self.pedir(&ctx, Accion::Abrir(None));
            }
            let rec = self.aj.recientes.clone();
            ui.menu_button(comun::icono(ico::RECIENTES, 17.0), |ui| {
                ui.set_min_width(240.0);
                if rec.is_empty() {
                    ui.label(RichText::new(i.t("No recent documents", "Sin documentos recientes")).color(p.texto2));
                }
                for r in &rec {
                    let nombre = r.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let dir = r.parent().map(|d| d.display().to_string()).unwrap_or_default();
                    if ui.button(nombre).on_hover_text(dir).clicked() {
                        self.pedir(&ctx, Accion::Abrir(Some(r.clone())));
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text(i.t("Recent documents", "Documentos recientes"));
            if comun::boton_primario(ui, i.t("Save", "Guardar")).on_hover_text(i.t("Save (Ctrl+S) · Save as (Ctrl+Shift+S)", "Guardar (Ctrl+S) · Guardar como (Ctrl+Shift+S)")).clicked() {
                self.guardar();
            }
            if ui.button(i.t("Save as…", "Guardar como…")).clicked() {
                self.guardar_como();
            }
            if boton_ico(ui, ico::HTML, i.t("Export to HTML (Ctrl+Shift+E)", "Exportar a HTML (Ctrl+Shift+E)")).clicked() {
                self.exportar_html();
            }
            ui.separator();
            for (c, tip, f) in [
                (ico::NEGRITA, i.t("Bold (Ctrl+B)", "Negrita (Ctrl+B)"), Formato::Negrita),
                (ico::CURSIVA, i.t("Italic (Ctrl+I)", "Cursiva (Ctrl+I)"), Formato::Cursiva),
                (ico::TITULO, i.t("Heading (Ctrl+1/2/3, Ctrl+0 clears)", "Título (Ctrl+1/2/3, Ctrl+0 quita)"), Formato::Titulo(2)),
                (ico::LISTA, i.t("Bulleted list (Ctrl+Shift+L)", "Lista (Ctrl+Shift+L)"), Formato::Lista),
                (ico::NUMEROS, i.t("Numbered list", "Lista numerada"), Formato::Numerada),
                (ico::CITA, i.t("Quote", "Cita"), Formato::Cita),
                (ico::CODIGO, i.t("Inline code", "Código"), Formato::Codigo),
                (ico::ENLACE, i.t("Link (Ctrl+K)", "Enlace (Ctrl+K)"), Formato::Enlace),
            ] {
                if boton_ico(ui, c, tip).clicked() {
                    self.formato(&ctx, f);
                }
            }
            ui.separator();
            let antes = self.aj.vista;
            ui.selectable_value(&mut self.aj.vista, Vista::Leer, i.t("Read", "Leer"));
            ui.selectable_value(&mut self.aj.vista, Vista::Dividido, i.t("Split", "Dividido"));
            ui.selectable_value(&mut self.aj.vista, Vista::Editar, i.t("Edit", "Editar"));
            if antes != self.aj.vista {
                self.guardar_ajustes();
            }
        });
        if self.bus.abierto {
            self.barra_busqueda(ui);
        }
        ui.add_space(4.0);
    }

    fn barra_busqueda(&mut self, ui: &mut egui::Ui) {
        let i = self.idioma;
        let p = Paleta::actual(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut self.bus.q).hint_text(i.t("Find", "Buscar")).desired_width(160.0));
            if self.bus.enfocar {
                r.request_focus();
                self.bus.enfocar = false;
            }
            if r.lost_focus() && ui.input(|x| x.key_pressed(Key::Enter)) {
                let d = if ui.input(|x| x.modifiers.shift) { -1 } else { 1 };
                self.mover_busqueda(d);
                r.request_focus();
            }
            let n = self.bus.car.len();
            let cuenta = if self.bus.q.is_empty() {
                String::new()
            } else if n == 0 {
                i.t("No matches", "Sin resultados").to_string()
            } else {
                format!("{} / {n}", self.bus.actual + 1)
            };
            ui.label(RichText::new(cuenta).color(if n == 0 && !self.bus.q.is_empty() { p.peligro } else { p.texto2 }));
            if boton_ico(ui, ico::ARRIBA, i.t("Previous (Shift+F3)", "Anterior (Mayús+F3)")).clicked() {
                self.mover_busqueda(-1);
            }
            if boton_ico(ui, ico::ABAJO, i.t("Next (F3)", "Siguiente (F3)")).clicked() {
                self.mover_busqueda(1);
            }
            ui.toggle_value(&mut self.bus.mayus, "Aa").on_hover_text(i.t("Match case", "Distinguir mayúsculas"));
            ui.add(egui::TextEdit::singleline(&mut self.bus.por).hint_text(i.t("Replace with", "Reemplazar por")).desired_width(140.0));
            if ui.add_enabled(n > 0, egui::Button::new(i.t("Replace", "Reemplazar"))).clicked() {
                self.reemplazar(false);
            }
            if ui.add_enabled(n > 0, egui::Button::new(i.t("All", "Todo"))).clicked() {
                self.reemplazar(true);
            }
            if boton_ico(ui, comun::ic::CERRAR, i.t("Close (Esc)", "Cerrar (Esc)")).clicked() {
                self.bus.abierto = false;
            }
        });
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        let p = Paleta::actual(ui.ctx());
        let fuente = TextStyle::Monospace.resolve(ui.style());
        let marcas: Vec<Range<usize>> = if self.bus.abierto {
            self.bus.byt.iter().filter(|r| r.end <= self.texto.len() && self.texto.is_char_boundary(r.start) && self.texto.is_char_boundary(r.end)).cloned().collect()
        } else {
            vec![]
        };
        let activo = self.bus.actual;
        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, ancho: f32| {
            let mut job = trabajo(buf.as_str(), &marcas, activo, &p, fuente.clone());
            job.wrap.max_width = ancho;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let mut cambio = false;
        let saltar_a = if self.bus.saltar && self.bus.abierto { self.bus.car.get(self.bus.actual).map(|r| r.start) } else { None };
        self.bus.saltar = false;
        egui::ScrollArea::vertical().id_salt("fuente").auto_shrink([false, false]).show(ui, |ui| {
            let out = egui::TextEdit::multiline(&mut self.texto)
                .id(self.editor_id)
                .font(TextStyle::Monospace)
                .frame(egui::Frame::new().inner_margin(egui::Margin::same(20)))
                .desired_width(f32::INFINITY)
                .lock_focus(true)
                .min_size(ui.available_size())
                .layouter(&mut layouter)
                .show(ui);
            cambio = out.response.changed();
            if let Some(c) = saltar_a {
                let r = out.galley.pos_from_cursor(CCursor::new(c)).translate(out.galley_pos.to_vec2());
                ui.scroll_to_rect(r.expand2(egui::vec2(0.0, 40.0)), Some(egui::Align::Center));
            }
        });
        if cambio {
            self.cambiado();
        }
    }

    fn vista_previa(&mut self, ui: &mut egui::Ui) {
        let i = self.idioma;
        if self.texto.trim().is_empty() {
            if comun::vacio(ui, comun::ic::ARCHIVO, i.t("Nothing to preview", "Nada que mostrar"), i.t("Write something or open a Markdown file.", "Escribe algo o abre un archivo Markdown."), i.t("Open a file", "Abrir un archivo")) {
                let ctx = ui.ctx().clone();
                self.pedir(&ctx, Accion::Abrir(None));
            }
            return;
        }
        let mut v = CommonMarkViewer::new();
        if let Some(dir) = self.ruta.as_deref().and_then(Path::parent) {
            v = v.default_implicit_uri_scheme(format!("file://{}/", dir.display().to_string().replace('\\', "/")));
        }
        ui.style_mut().url_in_tooltip = true;
        let opc = CommonMarkScrollOptions::default().content_margin(egui::Margin::symmetric(24, 16));
        v.show_scrollable(egui::Id::unique("vista-previa"), ui, &mut self.cache, &opc, &self.texto);
    }

    fn dialogo_cambios(&mut self, ctx: &egui::Context) {
        let Some(acc) = self.pendiente.clone() else { return };
        let i = self.idioma;
        let nombre = self.nombre();
        let mut decision: Option<Option<bool>> = None; // Some(Some(true)) guardar, Some(Some(false)) descartar, Some(None) cancelar
        let m = egui::Modal::new(egui::Id::unique("confirmar-cambios")).show(ctx, |ui| {
            ui.set_max_width(360.0);
            ui.heading(i.t("Save your changes?", "¿Guardar los cambios?"));
            ui.add(egui::Label::new(format!("{} {nombre}", i.t("Unsaved changes in", "Hay cambios sin guardar en"))).wrap());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if comun::boton_primario(ui, i.t("Save", "Guardar")).clicked() {
                    decision = Some(Some(true));
                }
                if ui.button(i.t("Don't save", "No guardar")).clicked() {
                    decision = Some(Some(false));
                }
                if ui.button(i.t("Cancel", "Cancelar")).clicked() {
                    decision = Some(None);
                }
            });
        });
        if m.should_close() && decision.is_none() {
            decision = Some(None);
        }
        match decision {
            Some(Some(true)) => {
                if self.guardar() {
                    self.pendiente = None;
                    self.ejecutar(ctx, acc);
                }
            }
            Some(Some(false)) => {
                self.pendiente = None;
                self.sucio = false;
                self.ejecutar(ctx, acc);
            }
            Some(None) => self.pendiente = None,
            None => {}
        }
    }
}

fn boton_ico(ui: &mut egui::Ui, c: char, tip: &str) -> egui::Response {
    ui.add(egui::Button::new(comun::icono(c, 17.0)).min_size(egui::vec2(34.0, 32.0))).on_hover_text(tip)
}

#[derive(Clone, Copy, PartialEq)]
enum Linea {
    Normal,
    Titulo,
    Tenue,
}

/// Texto del editor con color por tipo de línea (títulos, citas, bloques de código) y las
/// coincidencias de la búsqueda con fondo.
fn trabajo(texto: &str, marcas: &[Range<usize>], activo: usize, p: &Paleta, fuente: FontId) -> LayoutJob {
    let mut lineas: Vec<(usize, Linea)> = vec![];
    let mut en_codigo = false;
    let mut pos = 0;
    for l in texto.split_inclusive('\n') {
        let s = l.trim_start();
        let tipo = if s.starts_with("```") || s.starts_with("~~~") {
            en_codigo = !en_codigo;
            Linea::Tenue
        } else if en_codigo || s.starts_with('>') {
            Linea::Tenue
        } else if s.starts_with('#') {
            Linea::Titulo
        } else {
            Linea::Normal
        };
        lineas.push((pos, tipo));
        pos += l.len();
    }
    let mut cortes: Vec<usize> = vec![0, texto.len()];
    cortes.extend(lineas.iter().map(|l| l.0));
    for m in marcas {
        cortes.push(m.start);
        cortes.push(m.end);
    }
    cortes.sort_unstable();
    cortes.dedup();
    let azul = if p.oscuro { Color32::from_rgb(0x64, 0xb5, 0xff) } else { Color32::from_rgb(0x00, 0x58, 0xb0) };
    let (fondo, fondo_act) = if p.oscuro { (Color32::from_rgb(0x5c, 0x4f, 0x00), Color32::from_rgb(0xa8, 0x6a, 0x00)) } else { (Color32::from_rgb(0xff, 0xf1, 0xa8), Color32::from_rgb(0xff, 0xc0, 0x4d)) };
    let mut job = LayoutJob::default();
    let (mut li, mut mi) = (0, 0);
    for w in cortes.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a >= b || b > texto.len() {
            continue;
        }
        while li + 1 < lineas.len() && lineas[li + 1].0 <= a {
            li += 1;
        }
        while mi < marcas.len() && marcas[mi].end <= a {
            mi += 1;
        }
        let color = match lineas.get(li).map(|l| l.1).unwrap_or(Linea::Normal) {
            Linea::Normal => p.texto,
            Linea::Titulo => azul,
            Linea::Tenue => p.texto2,
        };
        let fondo = match marcas.get(mi) {
            Some(m) if m.start <= a => if mi == activo { fondo_act } else { fondo },
            _ => Color32::TRANSPARENT,
        };
        let color = if fondo == Color32::TRANSPARENT { color } else if p.oscuro { Color32::WHITE } else { Color32::BLACK };
        job.append(&texto[a..b], 0.0, TextFormat { font_id: fuente.clone(), color, background: fondo, ..Default::default() });
    }
    job
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let i = self.idioma;

        if ctx.input(|x| x.viewport().close_requested()) && self.sucio && !self.puede_cerrar {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pendiente = Some(Accion::Cerrar);
        }
        if self.pendiente.is_none() {
            self.atajos(&ctx);
            if let Some(p) = ctx.input(|x| x.raw.dropped_files.first().map(|f| f.path().to_path_buf())) {
                self.pedir(&ctx, Accion::Abrir(Some(p)));
            }
        }
        self.refrescar_busqueda();
        if self.stats_rev != self.rev {
            self.stats = logica::stats(&self.texto);
            self.stats_rev = self.rev;
        }
        let titulo = format!("{}{} — Plano", self.nombre(), if self.sucio { " •" } else { "" });
        if titulo != self.titulo {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo = titulo;
        }

        egui::Panel::top("barra").show(ui, |ui| self.barra(ui));

        egui::Panel::bottom("estado").show(ui, |ui| {
            let p = Paleta::actual(&ctx);
            let s = self.stats;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} {} · {} {} · {} {} · ~{} min",
                        s.palabras,
                        i.t("words", "palabras"),
                        s.caracteres,
                        i.t("characters", "caracteres"),
                        s.lineas,
                        i.t("lines", "líneas"),
                        s.minutos.max(1)
                    ))
                    .small()
                    .color(p.texto2),
                );
                self.aviso.mostrar(ui);
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(Paleta::actual(&ctx).superficie)).show(ui, |ui| {
            let r = ui.available_rect_before_wrap();
            match self.aj.vista {
                Vista::Editar => {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| self.editor(ui));
                }
                Vista::Leer => {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| self.vista_previa(ui));
                }
                Vista::Dividido => {
                    let ancho = r.width() >= 760.0;
                    let (a, b, linea) = if ancho {
                        let m = r.center().x;
                        (egui::Rect::from_min_max(r.min, egui::pos2(m - 0.5, r.max.y)), egui::Rect::from_min_max(egui::pos2(m + 0.5, r.min.y), r.max), [egui::pos2(m, r.min.y), egui::pos2(m, r.max.y)])
                    } else {
                        let m = r.center().y;
                        (egui::Rect::from_min_max(r.min, egui::pos2(r.max.x, m - 0.5)), egui::Rect::from_min_max(egui::pos2(r.min.x, m + 0.5), r.max), [egui::pos2(r.min.x, m), egui::pos2(r.max.x, m)])
                    };
                    ui.scope_builder(egui::UiBuilder::new().max_rect(a), |ui| {
                        ui.set_clip_rect(a);
                        self.editor(ui)
                    });
                    ui.scope_builder(egui::UiBuilder::new().max_rect(b), |ui| {
                        ui.set_clip_rect(b);
                        self.vista_previa(ui)
                    });
                    ui.painter().line_segment(linea, egui::Stroke::new(1.0, Paleta::actual(&ctx).separador));
                }
            }
        });

        // Soltar un archivo: aviso mientras se arrastra
        if ctx.input(|x| !x.raw.hovered_files.is_empty()) {
            let pantalla = ctx.content_rect();
            let capa = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("soltar")));
            capa.rect_filled(pantalla, 0.0, Color32::from_black_alpha(140));
            capa.text(pantalla.center(), egui::Align2::CENTER_CENTER, i.t("Drop a Markdown file to open it", "Suelta un archivo Markdown para abrirlo"), FontId::proportional(20.0), Color32::WHITE);
        }

        self.dialogo_cambios(&ctx);
    }
}

fn main() -> eframe::Result {
    comun::ejecutar(MARCA, App::new)
}
