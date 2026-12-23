use std::collections::{HashMap, HashSet};

use crate::models::{CheckResult, CheckRule, HtmlStats, ValidateResponse};

const VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

#[derive(Debug, Clone)]
pub struct ParsedTag {
    pub name: String,
    pub attrs: HashMap<String, String>,
    pub is_closing: bool,
    pub self_closing: bool,
}

#[derive(Debug, Clone)]
pub struct ParseSummary {
    pub tags: Vec<ParsedTag>,
    pub has_doctype: bool,
    pub unclosed: Vec<String>,
    pub mismatched: Vec<String>,
}

pub fn parse_html(input: &str) -> ParseSummary {
    let lower_start = input.trim_start().to_ascii_lowercase();
    let has_doctype = lower_start.starts_with("<!doctype html");

    let mut tags = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut mismatched = Vec::new();

    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip HTML comments <!-- ... -->
            if input[i..].starts_with("<!--") {
                if let Some(end) = input[i + 4..].find("-->") {
                    i += 4 + end + 3;
                    continue;
                } else {
                    break;
                }
            }
            // Skip <!DOCTYPE ...> or declarations
            if input[i..].starts_with("<!") || input[i..].starts_with("<?") {
                if let Some(end) = input[i..].find('>') {
                    i += end + 1;
                    continue;
                } else {
                    break;
                }
            }

            // Find matching '>' outside quotes
            let mut j = i + 1;
            let mut in_quote: Option<u8> = None;
            while j < bytes.len() {
                let b = bytes[j];
                if let Some(q) = in_quote {
                    if b == q {
                        in_quote = None;
                    }
                } else if b == b'"' || b == b'\'' {
                    in_quote = Some(b);
                } else if b == b'>' {
                    break;
                }
                j += 1;
            }
            if j >= bytes.len() {
                break;
            }

            let raw_inside = input[i + 1..j].trim();
            if let Some(tag) = parse_tag_inside(raw_inside) {
                let is_void = VOID_TAGS.contains(&tag.name.as_str());
                if tag.is_closing {
                    if let Some(pos) = stack.iter().rposition(|t| t == &tag.name) {
                        if pos != stack.len() - 1 {
                            let expected = stack.last().cloned().unwrap_or_default();
                            mismatched.push(format!(
                                "Se cerró </{}> antes de cerrar <{}>",
                                tag.name, expected
                            ));
                        }
                        stack.remove(pos);
                    } else if !is_void {
                        mismatched.push(format!(
                            "Encontraste </{}> sin una etiqueta de apertura <{}>",
                            tag.name, tag.name
                        ));
                    }
                } else if !tag.self_closing && !is_void {
                    stack.push(tag.name.clone());
                }
                tags.push(tag);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }

    stack.reverse();
    ParseSummary {
        tags,
        has_doctype,
        unclosed: stack,
        mismatched,
    }
}

fn parse_tag_inside(raw: &str) -> Option<ParsedTag> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }

    let is_closing = if let Some(rest) = s.strip_prefix('/') {
        s = rest.trim();
        true
    } else {
        false
    };

    let self_closing = if !is_closing && s.ends_with('/') {
        s = s[..s.len() - 1].trim();
        true
    } else {
        false
    };

    // Extract tag name
    let name_end = s
        .find(|c: char| c.is_whitespace() || c == '/')
        .unwrap_or(s.len());
    let name = s[..name_end].to_ascii_lowercase();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }

    let rest = if name_end < s.len() {
        s[name_end..].trim()
    } else {
        ""
    };
    let attrs = if is_closing {
        HashMap::new()
    } else {
        parse_attrs(rest)
    };

    Some(ParsedTag {
        name,
        attrs,
        is_closing,
        self_closing,
    })
}

fn parse_attrs(input: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }

        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' && chars[i] != '/' {
            i += 1;
        }
        let key: String = chars[start..i].iter().collect();
        let key = key.to_ascii_lowercase();
        if key.is_empty() {
            i += 1;
            continue;
        }

        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }

        let value = if i < chars.len() && chars[i] == '=' {
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                let q = chars[i];
                i += 1;
                let vstart = i;
                while i < chars.len() && chars[i] != q {
                    i += 1;
                }
                let val: String = chars[vstart..i].iter().collect();
                if i < chars.len() {
                    i += 1;
                }
                val
            } else {
                let vstart = i;
                while i < chars.len() && !chars[i].is_whitespace() {
                    i += 1;
                }
                chars[vstart..i].iter().collect()
            }
        } else {
            // Boolean attribute like `required` or `open`
            "true".to_string()
        };

        map.insert(key, value);
    }

    map
}

pub fn evaluate_html(
    html: &str,
    rules: &[CheckRule],
    module_xp: u32,
) -> ValidateResponse {
    let parsed = parse_html(html);
    let opening_tags: Vec<&ParsedTag> = parsed.tags.iter().filter(|t| !t.is_closing).collect();
    let unique: HashSet<&str> = opening_tags.iter().map(|t| t.name.as_str()).collect();

    let mut warnings = Vec::new();
    // Friendly accessibility & hygiene warnings
    let h1_count = opening_tags.iter().filter(|t| t.name == "h1").count();
    if h1_count > 1 {
        warnings.push(
            "Consejo de accesibilidad: usa solo un <h1> por página como título principal."
                .to_string(),
        );
    }
    for img in opening_tags.iter().filter(|t| t.name == "img") {
        match img.attrs.get("alt") {
            None => warnings.push(
                "A una imagen <img> le falta el atributo alt=\"...\" para personas con lector de pantalla."
                    .to_string(),
            ),
            Some(v) if v.trim().is_empty() => warnings.push(
                "El atributo alt=\"\" de tu imagen está vacío; describe brevemente qué muestra."
                    .to_string(),
            ),
            _ => {}
        }
    }
    if !parsed.unclosed.is_empty() {
        warnings.push(format!(
            "Etiquetas sin cerrar detectadas: {}.",
            parsed
                .unclosed
                .iter()
                .map(|t| format!("<{t}>"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for m in &parsed.mismatched {
        warnings.push(m.clone());
    }

    let html_lower = html.to_ascii_lowercase();
    let mut checks = Vec::new();

    for rule in rules {
        let (passed, label, detail) = match rule {
            CheckRule::BalancedTags { label } => {
                let ok = parsed.unclosed.is_empty() && parsed.mismatched.is_empty();
                let detail = if ok {
                    None
                } else if !parsed.unclosed.is_empty() {
                    Some(format!(
                        "Falta cerrar: {}",
                        parsed
                            .unclosed
                            .iter()
                            .map(|t| format!("</{t}>"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                } else {
                    parsed.mismatched.first().cloned()
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasTag { tag, label } => {
                let needle = tag.to_ascii_lowercase();
                let ok = opening_tags.iter().any(|t| t.name == needle);
                let detail = if ok {
                    None
                } else {
                    Some(format!("Agrega una etiqueta <{needle}>."))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasTagAtLeast { tag, min, label } => {
                let needle = tag.to_ascii_lowercase();
                let count = opening_tags.iter().filter(|t| t.name == needle).count();
                let ok = count >= *min;
                let detail = if ok {
                    None
                } else {
                    Some(format!("Llevas {count} de {min} etiquetas <{needle}>."))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasAttr { tag, attr, label } => {
                let tname = tag.to_ascii_lowercase();
                let aname = attr.to_ascii_lowercase();
                let ok = opening_tags
                    .iter()
                    .any(|t| t.name == tname && t.attrs.contains_key(&aname));
                let detail = if ok {
                    None
                } else {
                    Some(format!("A <{tname}> le falta el atributo {aname}."))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasAttrContaining {
                tag,
                attr,
                value,
                label,
            } => {
                let tname = tag.to_ascii_lowercase();
                let aname = attr.to_ascii_lowercase();
                let val_lower = value.to_ascii_lowercase();
                let ok = opening_tags.iter().any(|t| {
                    t.name == tname
                        && t.attrs
                            .get(&aname)
                            .is_some_and(|v| v.to_ascii_lowercase().contains(&val_lower))
                });
                let detail = if ok {
                    None
                } else {
                    Some(format!(
                        "Asegúrate de que <{tname}> tenga {aname} con \"{value}\"."
                    ))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasAttrNonEmpty { tag, attr, label } => {
                let tname = tag.to_ascii_lowercase();
                let aname = attr.to_ascii_lowercase();
                let ok = opening_tags.iter().any(|t| {
                    t.name == tname
                        && t.attrs
                            .get(&aname)
                            .is_some_and(|v| !v.trim().is_empty())
                });
                let detail = if ok {
                    None
                } else {
                    Some(format!(
                        "El atributo {aname} de <{tname}> no debe estar vacío."
                    ))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::SingleH1 { label } => {
                let ok = h1_count == 1;
                let detail = if ok {
                    None
                } else if h1_count == 0 {
                    Some("Agrega exactamente un <h1> como título principal.".to_string())
                } else {
                    Some(format!(
                        "Tienes {h1_count} etiquetas <h1>; deja solo una y usa <h2> para subtítulos."
                    ))
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasDoctype { label } => {
                let ok = parsed.has_doctype;
                let detail = if ok {
                    None
                } else {
                    Some("Empieza tu archivo con <!DOCTYPE html> en la primera línea.".to_string())
                };
                (ok, label.clone(), detail)
            }
            CheckRule::HasSubstring { text, label } => {
                let ok = html_lower.contains(&text.to_ascii_lowercase());
                let detail = if ok {
                    None
                } else {
                    Some(format!("No encontré \"{text}\" en tu código todavía."))
                };
                (ok, label.clone(), detail)
            }
        };

        checks.push(CheckResult {
            label,
            passed,
            detail,
        });
    }

    let total = checks.len() as u32;
    let score = checks.iter().filter(|c| c.passed).count() as u32;
    let passed_all = total > 0 && score == total;

    let mascot_message = if total == 0 {
        if parsed.unclosed.is_empty() && parsed.mismatched.is_empty() {
            "¡Qué código tan limpio! Oli revisó tus etiquetas y todo abre y cierra en orden."
                .to_string()
        } else {
            "Buen experimento. Revisa las notas de Oli para cerrar las etiquetas pendientes."
                .to_string()
        }
    } else if passed_all {
        "¡Brillante! Todas las pruebas pasaron en Rust. ¡Oli te da un choca esos cinco de río!"
            .to_string()
    } else if score == 0 {
        "Vamos paso a paso: revisa la primera casilla de la lista y prueba con los botones rápidos."
            .to_string()
    } else {
        format!(
            "¡Vas por muy buen camino! Ya cumpliste {score} de {total} pasos. Solo faltan los que están en ámbar."
        )
    };

    ValidateResponse {
        passed_all,
        score,
        total,
        xp_awarded: if passed_all { module_xp } else { 0 },
        mascot_message,
        checks,
        warnings,
        stats: HtmlStats {
            total_tags: opening_tags.len(),
            unique_tags: unique.len(),
            has_doctype: parsed.has_doctype,
            unclosed_tags: parsed.unclosed,
            mismatched_tags: parsed.mismatched,
        },
    }
}
