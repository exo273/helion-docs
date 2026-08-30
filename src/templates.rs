use super::*;
use crate::styles::Style;

const NAMES: [&str; 4] = [
    "Informe ejecutivo",
    "Carta formal",
    "Contrato",
    "Trabajo universitario",
];
pub fn example(index: usize) -> Doc {
    let mut s = State::default();
    let accent = [0x145e68, 0x88492c, 0x233861, 0x61428a][index];
    s.doc().initial.normal.header = [
        "ESTRATEGIA     /     INFORME",
        "[ORGANIZACIÓN]",
        "[ORGANIZACIÓN]     /     ACUERDOS",
        "[UNIVERSIDAD]     /     [FACULTAD]",
    ][index]
        .into();
    s.doc().initial.normal.footer = [
        "[Equipo]     ·     [Fecha]",
        "[Dirección]     ·     [Contacto]",
        "[Referencia]     ·     Borrador",
        "[Asignatura]     ·     [Semestre]",
    ][index]
        .into();
    s.doc().initial.normal.number = index != 1;
    s.define(
        "MeridianHeadings",
        Style {
            name: "Títulos del documento".into(),
            parent: "Normal".into(),
            family: Some(if index >= 2 {
                "Liberation Serif".into()
            } else {
                "Liberation Sans".into()
            }),
            bold: Some(true),
            ink: Some(accent),
            ..Default::default()
        },
    );
    for n in 1..=3 {
        let style = s.doc().styles.get_mut(&format!("Heading{n}")).unwrap();
        style.parent = "MeridianHeadings".into();
        style.family = None;
        style.ink = None;
        style.bold = None;
        style.size = Some([26., 16., 13.][n - 1]);
    }
    s.define(
        "MeridianNote",
        Style {
            name: "Detalle".into(),
            parent: "Normal".into(),
            italic: Some(true),
            ink: Some(accent),
            after: Some(18.),
            ..Default::default()
        },
    );
    let mut line = |level: u8, text: &str, depth: Option<u8>| {
        if !s.doc.text.is_empty() {
            s.enter(false)
        }
        if level == 4 {
            s.apply_style("MeridianNote")
        } else {
            s.style(level)
        }
        s.paras(|p| {
            p.list = if depth.is_some() { 2 } else { 0 };
            p.depth = depth.unwrap_or(0);
            p.after = 10.;
        });
        s.replace(text);
    };
    match index {
        0 => {
            line(1, "Informe de resultados", None);
            line(4, "[Proyecto]   /   [Periodo]   /   [Responsable]", None);
            line(2, "Resumen ejecutivo", None);
            line(
                0,
                "[Explica qué cambió durante el periodo, por qué importa y qué decisión requiere el equipo.]",
                None,
            );
            line(2, "Indicadores clave", None);
            line(
                0,
                "[Indicador]     ·     [Meta]     ·     [Resultado]     ·     [Variación]",
                None,
            );
            line(2, "Hallazgos", None);
            line(
                0,
                "[Relaciona cada hallazgo con la evidencia que lo respalda.]",
                None,
            );
            line(2, "Próximos pasos", None);
            line(0, "[Acción prioritaria, responsable y plazo]", Some(0));
            line(0, "[Seguimiento y fecha de revisión]", Some(0));
        }
        1 => {
            line(1, "[Nombre y apellido]", None);
            line(4, "[Cargo]   ·   [Correo]   ·   [Teléfono]", None);
            line(0, "[Ciudad], [día] de [mes] de [año]", None);
            line(0, "[Destinatario]", None);
            line(0, "[Cargo y organización]", None);
            line(2, "Asunto · [Motivo de la carta]", None);
            line(0, "Estimado/a [nombre],", None);
            line(
                0,
                "[Presenta el motivo de esta comunicación y los antecedentes relevantes.]",
                None,
            );
            line(
                0,
                "[Indica la acción solicitada, el plazo y cómo responder.]",
                None,
            );
            line(0, "Atentamente,", None);
            line(4, "[Firma y nombre]", None);
        }
        2 => {
            line(1, "Contrato de servicios", None);
            line(4, "[Ciudad]   ·   [Fecha]   ·   [Referencia]", None);
            line(0, "[Identifica a las partes y a sus representantes.]", None);
            line(2, "Objeto del contrato", Some(0));
            line(3, "Alcance", Some(1));
            line(
                0,
                "[Describe los servicios incluidos y las exclusiones.]",
                None,
            );
            line(3, "Entregables", Some(1));
            line(
                0,
                "[Detalla los resultados y los criterios de aceptación.]",
                None,
            );
            line(2, "Plazos y condiciones", Some(0));
            line(
                0,
                "[Completa los hitos, importes y condiciones acordadas.]",
                None,
            );
            line(
                4,
                "[Firma de la primera parte]                       [Firma de la segunda parte]",
                None,
            );
        }
        _ => {
            line(1, "[Título de la investigación]", None);
            line(
                4,
                "[Autoría]   ·   [Curso]   ·   [Docente]   ·   [Fecha]",
                None,
            );
            for (title, body) in [
                (
                    "Resumen",
                    "[Sintetiza la pregunta, el método y los principales hallazgos.]",
                ),
                (
                    "Introducción",
                    "[Presenta el problema, su contexto y los objetivos.]",
                ),
                (
                    "Metodología",
                    "[Describe las fuentes y el procedimiento de análisis.]",
                ),
                (
                    "Resultados y discusión",
                    "[Expón los resultados y contrástalos con la bibliografía.]",
                ),
                (
                    "Conclusiones",
                    "[Responde a la pregunta inicial y explica las limitaciones.]",
                ),
                (
                    "Referencias",
                    "[Incluye las fuentes según la norma de tu institución.]",
                ),
            ] {
                line(2, title, None);
                line(0, body, None);
            }
        }
    }
    Rc::unwrap_or_clone(s.doc)
}
fn save(folder: &Path, title: &str, d: &Doc) -> Result<()> {
    let title = title.trim();
    if title.is_empty()
        || title.starts_with('.')
        || title.contains('/')
        || title.len() > 160
        || title.chars().any(char::is_control)
    {
        return Err("Elige un nombre válido para la plantilla.".into());
    }
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let target = folder.join(format!("{title}.docx"));
    if target.exists() {
        return Err("Ya existe una plantilla con ese nombre.".into());
    }
    files::checked_write(&target, &word::encode(d)?, None).map(|_| ())
}
impl Ui {
    pub fn save_template(self: &Rc<Self>) {
        let (w, b) = self.dialog("Guardar como plantilla");
        let input = gtk::Entry::builder()
            .placeholder_text("Nombre de la plantilla")
            .activates_default(true)
            .build();
        b.append(&input);
        let msg = label(
            "Se guardará una copia local con todo el contenido, incluidas las imágenes.",
            "dim-label",
        );
        msg.set_wrap(true);
        msg.set_max_width_chars(40);
        b.append(&msg);
        if !self.e.borrow().now.doc.warnings.is_empty() {
            let warn = label(
                "Algunos elementos importados pueden perderse en la copia.",
                "warning",
            );
            warn.set_wrap(true);
            b.append(&warn);
        }
        self.apply(&w, &b, move |u| {
            match save(
                &data().join("templates"),
                &input.text(),
                &u.e.borrow().now.doc,
            ) {
                Ok(()) => {
                    u.hint
                        .set_text("Plantilla guardada en Archivo → Plantillas");
                    true
                }
                Err(e) => {
                    msg.set_text(&e);
                    false
                }
            }
        });
    }
}
