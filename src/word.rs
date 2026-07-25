use crate::model::*;
use roxmltree::{Document, Node};
use std::{
    collections::HashMap,
    io::{Cursor, Read, Write},
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture""#;
fn esc(s: &str) -> String {
    let text:String=s.chars().filter(|&c|matches!(c,'\t'|'\n'|'\r'|' '..='\u{d7ff}'|'\u{e000}'..='\u{fffd}'|'\u{10000}'..='\u{10ffff}')).collect();
    gtk::glib::markup_escape_text(&text).to_string()
}
fn tw(n: f64) -> i32 {
    (n * 20.).round() as i32
}
fn msg(e: impl ToString) -> String {
    e.to_string()
}
fn put(z: &mut ZipWriter<Cursor<Vec<u8>>>, k: &str, b: impl AsRef<[u8]>) -> Result<()> {
    z.start_file(k, SimpleFileOptions::default()).map_err(msg)?;
    z.write_all(b.as_ref()).map_err(msg)
}
fn rel(id: &str, kind: &str, path: &str) -> String {
    format!(
        r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{path}"/>"#
    )
}
fn rels(s: &str) -> String {
    format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{s}</Relationships>"#
    )
}
fn font(f: &Font) -> String {
    let family = esc(&f.family);
    let mut s = format!(
        r#"<w:rPr><w:rFonts w:ascii="{family}" w:hAnsi="{family}" w:cs="{family}"/><w:b w:val="{}"/><w:i w:val="{}"/><w:strike w:val="{}"/><w:color w:val="{:06X}"/><w:sz w:val="{}"/>"#,
        f.bold,
        f.italic,
        f.strike,
        f.ink,
        (f.size * 2.).round()
    );
    if f.underline {
        s.push_str(r#"<w:u w:val="single"/>"#)
    }
    if let Some(c) = f.mark {
        s += &format!(r#"<w:shd w:val="clear" w:fill="{c:06X}"/>"#)
    }
    s + "</w:rPr>"
}
fn drawing(i: usize, im: &Image) -> String {
    let w = (im.w * 12700.) as i64;
    let h = (im.h * 12700.) as i64;
    format!(
        r#"<w:r><w:drawing><wp:inline><wp:extent cx="{w}" cy="{h}"/><wp:docPr id="{i}" name="Imagen {i}"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{i}" name="Imagen {i}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="img{i}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
    )
}
fn paragraph(d: &Doc, i: usize, r: std::ops::Range<usize>) -> String {
    let p = &d.paras[i];
    let mut s = String::from("<w:p><w:pPr>");
    if p.level > 0 {
        s += &format!(r#"<w:pStyle w:val="Heading{}"/>"#, p.level)
    }
    if p.page {
        s += "<w:pageBreakBefore/>"
    }
    if p.list > 0 {
        s += &format!(
            r#"<w:numPr><w:ilvl w:val="0"/><w:numId w:val="{}"/></w:numPr>"#,
            p.list
        )
    }
    let indent = if p.list > 0 { p.indent + 18. } else { p.indent };
    let first = if p.list > 0 { -18. } else { p.first };
    s += &format!(
        r#"<w:spacing w:before="{}" w:after="{}" w:line="{}" w:lineRule="auto"/><w:ind w:left="{}" w:{}="{}"/><w:jc w:val="{}"/>{}</w:pPr>"#,
        tw(p.before),
        tw(p.after),
        (p.line * 240.).round(),
        tw(indent),
        if first < 0. { "hanging" } else { "firstLine" },
        tw(first.abs()),
        ["left", "center", "right", "both"][p.align as usize],
        font(&p.font)
    );
    if let Some(im) = &p.image {
        s += &drawing(i + 1, im)
    }
    for (a, f) in d.runs(r) {
        let text = esc(&d.text[a].replace('\u{fffc}', ""))
            .replace('\t', "</w:t><w:tab/><w:t xml:space=\"preserve\">")
            .replace('\u{2028}', "</w:t><w:br/><w:t xml:space=\"preserve\">");
        s += &format!(
            r#"<w:r>{}<w:t xml:space="preserve">{text}</w:t></w:r>"#,
            font(f)
        )
    }
    s + "</w:p>"
}
