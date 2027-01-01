use super::*;
pub fn run(j: helion_core::cli::Job) -> helion_core::cli::Output {
    if j.index.is_some() {
        return Err("Docs does not use --index".into());
    }
    let d = match j.input.as_deref() {
        Some(p) => word::open(p)?,
        None => Doc::default(),
    };
    if j.action == "info" {
        return Ok(
            serde_json::json!({"paragraphs":d.paras.len(),"characters":d.text.chars().count()})
                .to_string()
                .into_bytes(),
        );
    }
    if j.action == "text" {
        return Ok(d.text.into_bytes());
    }
    match j.extension().as_str() {
        "docx" => word::encode(&d),
        "odt" => odt::encode(&d),
        "pdf" => layout::Book::new(&d).pdf(&d),
        "txt" => Ok(d.text.into_bytes()),
        _ => Err("Expected DOCX, ODT, TXT or PDF".into()),
    }
}
