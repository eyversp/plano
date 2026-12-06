//! Lógica pura del editor (sin egui): estadísticas, búsqueda, edición de formato, finales de línea,
//! recientes y exportación a HTML. Todos los índices de edición son de *caracteres*, no de bytes.

use std::ops::Range;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq, Default, Clone, Copy)]
pub struct Stats {
    pub palabras: usize,
    pub caracteres: usize,
    pub lineas: usize,
    /// Minutos de lectura a 200 palabras por minuto, redondeado hacia arriba.
    pub minutos: usize,
}

pub fn stats(t: &str) -> Stats {
    let palabras = t.split_whitespace().count();
    Stats {
        palabras,
        caracteres: t.chars().count(),
        lineas: if t.is_empty() { 0 } else { t.lines().count().max(1) },
        minutos: palabras.div_ceil(200),
    }
}

// ---- Archivos ----

/// Texto de un archivo: quita el BOM y pasa los finales CRLF a LF (devuelve si eran CRLF para
/// restaurarlos al guardar). Si no es UTF-8 válido lo lee como Windows-1252/Latin-1 y avisa.
pub struct Leido {
    pub texto: String,
    pub crlf: bool,
    pub latin1: bool,
}

pub fn leer_bytes(b: &[u8]) -> Leido {
    let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b);
    let (s, latin1) = match std::str::from_utf8(b) {
        Ok(s) => (s.to_string(), false),
        Err(_) => (b.iter().map(|&c| c as char).collect(), true),
    };
    let crlf = s.contains("\r\n");
    Leido { texto: if crlf { s.replace("\r\n", "\n") } else { s }, crlf, latin1 }
}

pub fn escribir_texto(t: &str, crlf: bool) -> String {
    if crlf { t.replace('\n', "\r\n") } else { t.to_string() }
}

/// Añade `ruta` a la cabeza de la lista de recientes (sin duplicados, máximo `max`).
pub fn push_reciente(lista: &mut Vec<PathBuf>, ruta: &Path, max: usize) {
    lista.retain(|p| p != ruta);
    lista.insert(0, ruta.to_path_buf());
    lista.truncate(max);
}

// ---- Búsqueda ----

fn igual(a: char, b: char, mayus: bool) -> bool {
    a == b || (!mayus && a.to_lowercase().eq(b.to_lowercase()))
}

/// Coincidencias como rangos de **caracteres**.
pub fn buscar(texto: &str, consulta: &str, mayus: bool) -> Vec<Range<usize>> {
    let q: Vec<char> = consulta.chars().collect();
    if q.is_empty() {
        return vec![];
    }
    let t: Vec<char> = texto.chars().collect();
    let mut r = vec![];
    let mut i = 0;
    while i + q.len() <= t.len() {
        if t[i..i + q.len()].iter().zip(&q).all(|(a, b)| igual(*a, *b, mayus)) {
            r.push(i..i + q.len());
            i += q.len();
        } else {
            i += 1;
        }
    }
    r
}

pub fn char_a_byte(t: &str, c: usize) -> usize {
    t.char_indices().nth(c).map_or(t.len(), |(b, _)| b)
}

/// Reemplaza las coincidencias dadas (rangos de caracteres, ordenados y sin solaparse).
pub fn reemplazar(texto: &str, rangos: &[Range<usize>], por: &str) -> String {
    let mut chars: Vec<char> = texto.chars().collect();
    for r in rangos.iter().rev() {
        chars.splice(r.clone(), por.chars());
    }
    chars.into_iter().collect()
}

// ---- Edición de formato ----

/// Resultado de una edición: texto nuevo y selección (en caracteres) que debe quedar.
pub type Edicion = (String, Range<usize>);

fn clamp(sel: &Range<usize>, n: usize) -> Range<usize> {
    sel.start.min(sel.end).min(n)..sel.start.max(sel.end).min(n)
}

fn de(c: &[char]) -> String {
    c.iter().collect()
}

/// Negrita/cursiva/código: si la selección ya está envuelta (dentro o justo fuera) quita el marcador;
/// si no, lo añade. Sin selección inserta el par y deja el cursor en medio.
pub fn envolver(texto: &str, sel: Range<usize>, marca: &str) -> Edicion {
    let c: Vec<char> = texto.chars().collect();
    let m: Vec<char> = marca.chars().collect();
    let k = m.len();
    let sel = clamp(&sel, c.len());
    let (a, b) = (sel.start, sel.end);
    // marcadores justo fuera de la selección
    if a >= k && b + k <= c.len() && c[a - k..a] == m[..] && c[b..b + k] == m[..] {
        let mut n = c[..a - k].to_vec();
        n.extend(&c[a..b]);
        n.extend(&c[b + k..]);
        return (de(&n), a - k..b - k);
    }
    // marcadores dentro de la selección
    if b - a >= 2 * k && c[a..a + k] == m[..] && c[b - k..b] == m[..] {
        let mut n = c[..a].to_vec();
        n.extend(&c[a + k..b - k]);
        n.extend(&c[b..]);
        return (de(&n), a..b - 2 * k);
    }
    let mut n = c[..a].to_vec();
    n.extend(&m);
    n.extend(&c[a..b]);
    n.extend(&m);
    n.extend(&c[b..]);
    (de(&n), a + k..b + k)
}

/// Rango de caracteres de las líneas que toca la selección (sin el salto final).
fn lineas_de(c: &[char], sel: &Range<usize>) -> Range<usize> {
    let ini = c[..sel.start].iter().rposition(|&x| x == '\n').map_or(0, |p| p + 1);
    // una selección que termina justo tras un salto no incluye la línea siguiente
    let fin_ref = if sel.end > sel.start && c.get(sel.end - 1) == Some(&'\n') { sel.end - 1 } else { sel.end };
    let fin = c[fin_ref..].iter().position(|&x| x == '\n').map_or(c.len(), |p| fin_ref + p);
    ini..fin
}

/// Título: `nivel` 1-3 pone `#`s en la línea del cursor; 0 los quita (texto normal).
pub fn titulo(texto: &str, cursor: usize, nivel: usize) -> Edicion {
    let c: Vec<char> = texto.chars().collect();
    let cur = cursor.min(c.len());
    let l = lineas_de(&c, &(cur..cur));
    let linea = &c[l.clone()];
    let hashes = linea.iter().take_while(|&&x| x == '#').count();
    let quita = if hashes > 0 && hashes <= 6 && linea.get(hashes) == Some(&' ') { hashes + 1 } else { 0 };
    let nuevo: String = if nivel == 0 { String::new() } else { format!("{} ", "#".repeat(nivel.min(6))) };
    let mut n = c[..l.start].to_vec();
    n.extend(nuevo.chars());
    n.extend(&c[l.start + quita..]);
    let delta = nuevo.chars().count() as isize - quita as isize;
    let pos = (cur as isize + delta).max(l.start as isize) as usize;
    (de(&n), pos..pos)
}

/// Prefijo de línea («- », «1. », «> »): si todas las líneas tocadas lo llevan lo quita, si no lo añade.
/// Con `numerada` la numeración sube línea a línea.
pub fn prefijo_lineas(texto: &str, sel: Range<usize>, prefijo: &str, numerada: bool) -> Edicion {
    let c: Vec<char> = texto.chars().collect();
    let sel = clamp(&sel, c.len());
    let l = lineas_de(&c, &sel);
    let bloque = de(&c[l.clone()]);
    let lineas: Vec<&str> = bloque.split('\n').collect();
    let patron = |s: &str| -> usize {
        if numerada {
            let d = s.chars().take_while(char::is_ascii_digit).count();
            if d > 0 && s[d..].starts_with(". ") { d + 2 } else { 0 }
        } else if s.starts_with(prefijo) {
            prefijo.len()
        } else {
            0
        }
    };
    let todas = lineas.iter().all(|s| patron(s) > 0);
    let nuevas: Vec<String> = lineas
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if todas {
                s[patron(s)..].to_string()
            } else if numerada {
                format!("{}. {}", i + 1, s)
            } else if patron(s) > 0 {
                s.to_string()
            } else {
                format!("{prefijo}{s}")
            }
        })
        .collect();
    let nb = nuevas.join("\n");
    let mut n = c[..l.start].to_vec();
    n.extend(nb.chars());
    n.extend(&c[l.end..]);
    (de(&n), l.start..l.start + nb.chars().count())
}

/// Enlace: envuelve la selección como `[texto](https://)` y deja seleccionada la URL.
pub fn enlace(texto: &str, sel: Range<usize>) -> Edicion {
    let c: Vec<char> = texto.chars().collect();
    let sel = clamp(&sel, c.len());
    let sel_txt = de(&c[sel.clone()]);
    let nombre = if sel_txt.is_empty() { "text".to_string() } else { sel_txt };
    let url = "https://";
    let ins = format!("[{nombre}]({url})");
    let mut n = c[..sel.start].to_vec();
    n.extend(ins.chars());
    n.extend(&c[sel.end..]);
    let ini_url = sel.start + nombre.chars().count() + 3;
    (de(&n), ini_url..ini_url + url.len())
}

// ---- Exportar a HTML ----

const CSS: &str = "body{font:17px/1.6 -apple-system,'Segoe UI',system-ui,sans-serif;max-width:720px;margin:48px auto;padding:0 24px;color:#1d1d1f;background:#fff}\
h1{font-size:2em;margin:0 0 16px}h2{font-size:1.5em;margin:32px 0 12px}h3{margin:24px 0 8px}\
p,ul,ol,blockquote,pre,table{margin:0 0 16px}blockquote{padding:4px 16px;border-left:3px solid #d2d2d7;color:#6e6e73}\
code{background:#f0f0f2;padding:2px 6px;border-radius:6px;font-size:.92em}pre{background:#f5f5f7;padding:16px;border-radius:10px;overflow:auto}pre code{background:none;padding:0}\
table{border-collapse:collapse}th,td{padding:8px 12px;border-bottom:1px solid #d2d2d7;text-align:left}img{max-width:100%;border-radius:10px}a{color:#0071e3}\
@media(prefers-color-scheme:dark){body{background:#1c1c1e;color:#f5f5f7}code{background:#2c2c2e}pre{background:#242426}blockquote{border-color:#3a3a3c;color:#a1a1a6}th,td{border-color:#3a3a3c}a{color:#0a84ff}}";

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Documento HTML completo. El HTML crudo del Markdown se escapa (se ve como texto): un `.md` ajeno
/// no puede meter scripts en el archivo exportado.
pub fn a_html(md: &str, titulo: &str) -> String {
    use pulldown_cmark::{Event, Options, Parser, html};
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES;
    let ev = Parser::new_ext(md, opts).map(|e| match e {
        Event::Html(h) | Event::InlineHtml(h) => Event::Text(h),
        e => e,
    });
    let mut cuerpo = String::new();
    html::push_html(&mut cuerpo, ev);
    format!(
        "<!doctype html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{}</title>\n<style>{CSS}</style>\n</head>\n<body>\n{cuerpo}</body>\n</html>\n",
        escapar(titulo)
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn estadisticas() {
        let s = stats("Hola mundo\nuna  línea más");
        assert_eq!((s.palabras, s.lineas, s.minutos), (5, 2, 1));
        assert_eq!(stats(""), Stats::default());
        assert_eq!(stats(&"a ".repeat(201)).minutos, 2);
    }

    #[test]
    fn lectura_y_finales_de_linea() {
        let l = leer_bytes(b"\xEF\xBB\xBFa\r\nb");
        assert_eq!((l.texto.as_str(), l.crlf, l.latin1), ("a\nb", true, false));
        assert_eq!(escribir_texto(&l.texto, l.crlf), "a\r\nb");
        let l = leer_bytes(b"caf\xe9");
        assert_eq!((l.texto.as_str(), l.latin1), ("café", true));
        assert!(!leer_bytes("ñ".as_bytes()).latin1);
    }

    #[test]
    fn recientes_sin_duplicados() {
        let mut v = vec![];
        for p in ["a", "b", "c", "a"] {
            push_reciente(&mut v, Path::new(p), 3);
        }
        assert_eq!(v, vec![PathBuf::from("a"), "c".into(), "b".into()]);
        push_reciente(&mut v, Path::new("d"), 3);
        assert_eq!(v.len(), 3);
    }

    #[test]
    fn busqueda_y_reemplazo() {
        assert_eq!(buscar("Hola hola HOLA", "hola", false), vec![0..4, 5..9, 10..14]);
        assert_eq!(buscar("Hola hola", "hola", true), vec![5..9]);
        assert!(buscar("abc", "", false).is_empty());
        // los índices son de caracteres aunque haya acentos
        assert_eq!(buscar("ñandú ñu", "ñu", false), vec![6..8]);
        let t = "aa bb aa";
        assert_eq!(reemplazar(t, &buscar(t, "aa", true), "X"), "X bb X");
        assert_eq!(char_a_byte("ñandú", 2), 3);
    }

    #[test]
    fn negrita_alterna() {
        let (t, s) = envolver("hola mundo", 5..10, "**");
        assert_eq!((t.as_str(), s.clone()), ("hola **mundo**", 7..12));
        let (t2, s2) = envolver(&t, s, "**");
        assert_eq!((t2.as_str(), s2), ("hola mundo", 5..10));
        // sin selección: par vacío con el cursor en medio
        let (t, s) = envolver("x", 1..1, "*");
        assert_eq!((t.as_str(), s), ("x**", 2..2));
        // selección que ya incluye los marcadores
        assert_eq!(envolver("a *b* c", 2..5, "*").0, "a b c");
    }

    #[test]
    fn titulos() {
        assert_eq!(titulo("hola\nmundo", 6, 2).0, "hola\n## mundo");
        assert_eq!(titulo("# hola", 2, 3), ("### hola".to_string(), 4..4));
        assert_eq!(titulo("## hola", 3, 0).0, "hola");
        assert_eq!(titulo("#hashtag", 1, 1).0, "# #hashtag");
        assert_eq!(titulo("", 0, 1).0, "# ");
    }

    #[test]
    fn listas_y_citas() {
        assert_eq!(prefijo_lineas("a\nb\nc", 0..3, "- ", false).0, "- a\n- b\nc");
        assert_eq!(prefijo_lineas("- a\n- b", 0..7, "- ", false).0, "a\nb");
        assert_eq!(prefijo_lineas("a\nb", 0..3, "", true).0, "1. a\n2. b");
        assert_eq!(prefijo_lineas("1. a\n2. b", 0..9, "", true).0, "a\nb");
        assert_eq!(prefijo_lineas("a\nb", 0..2, "> ", false).0, "> a\nb");
        // selección que termina tras el salto no toca la línea siguiente
        assert_eq!(prefijo_lineas("a\nb", 0..2, "- ", false).0, "- a\nb");
    }

    #[test]
    fn enlaces() {
        let (t, s) = enlace("ver docs ya", 4..8);
        assert_eq!(t, "ver [docs](https://) ya");
        assert_eq!(t.chars().skip(s.start).take(s.len()).collect::<String>(), "https://");
    }

    #[test]
    fn html_exportado_y_seguro() {
        let h = a_html("# Título\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n<script>alert(1)</script>\n\n**x**", "T <&>");
        assert!(h.contains("<h1>Título</h1>") && h.contains("<table>") && h.contains("<strong>x</strong>"));
        assert!(!h.contains("<script>alert") && h.contains("&lt;script&gt;"));
        assert!(h.contains("<title>T &lt;&amp;&gt;</title>"));
    }
}
