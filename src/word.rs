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
pub fn encode(d: &Doc) -> Result<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    put(
        &mut z,
        "_rels/.rels",
        rels(&rel("doc", "officeDocument", "word/document.xml")),
    )?;
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/>"#,
    );
    let mut links = String::new();
    let mut body = format!("<w:document {NS}><w:body>");
    let mut pos = 0;
    for (i, (p, t)) in d.paras.iter().zip(d.text.split('\n')).enumerate() {
        if let Some(im) = &p.image {
            let file = format!("media/{}.png", i + 1);
            put(&mut z, &format!("word/{file}"), &*im.png)?;
            links += &rel(&format!("img{}", i + 1), "image", &file)
        }
        if p.table {
            let cells: Vec<_> = t.split('\t').collect();
            let width =
                tw(d.paper.w - d.paper.margins[0] - d.paper.margins[2]) / cells.len() as i32;
            let first = i == 0 || !d.paras[i - 1].table;
            if first {
                body += r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders>"#;
                for border in ["top", "left", "bottom", "right", "insideH", "insideV"] {
                    body += &format!(r#"<w:{border} w:val="single" w:sz="4" w:color="9AAEC8"/>"#)
                }
                body += "</w:tblBorders></w:tblPr><w:tblGrid>";
                body += &format!(r#"<w:gridCol w:w="{width}"/>"#).repeat(cells.len());
                body += "</w:tblGrid>"
            }
            body += "<w:tr>";
            let mut k = pos;
            for cell in cells {
                body += &format!(r#"<w:tc><w:tcPr><w:tcW w:w="{width}" w:type="dxa"/>"#);
                if first {
                    body += r#"<w:shd w:fill="E6F0FF"/>"#
                }
                body += "</w:tcPr>";
                body += &paragraph(d, i, k..k + cell.len());
                body += "</w:tc>";
                k += cell.len() + 1
            }
            body += "</w:tr>";
            if !d.paras.get(i + 1).is_some_and(|p| p.table) {
                body += "</w:tbl>"
            }
        } else {
            body += &paragraph(d, i, pos..pos + t.len())
        }
        pos += t.len() + 1;
    }
    body += "<w:sectPr>";
    for (part, kind) in [
        ("document", "document.main"),
        ("styles", "styles"),
        ("numbering", "numbering"),
        ("header", "header"),
        ("footer", "footer"),
    ] {
        if part == "header" && d.header.is_empty()
            || part == "footer" && d.footer.is_empty() && !d.number
        {
            continue;
        }
        types += &format!(
            r#"<Override PartName="/word/{part}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        if part == "document" {
            continue;
        }
        links += &rel(part, part, &format!("{part}.xml"));
        if part == "footer" || part == "header" {
            let footer = part == "footer";
            let tag = if footer { "ftr" } else { "hdr" };
            let text = esc(if footer { &d.footer } else { &d.header });
            let num = if footer && d.number {
                r#"<w:r><w:tab/></w:r><w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple>"#
            } else {
                ""
            };
            let tab = tw(d.paper.w - d.paper.margins[0] - d.paper.margins[2]);
            put(
                &mut z,
                &format!("word/{part}.xml"),
                format!(
                    r#"<w:{tag} {NS}><w:p><w:pPr><w:tabs><w:tab w:val="right" w:pos="{tab}"/></w:tabs></w:pPr><w:r><w:rPr><w:sz w:val="18"/></w:rPr><w:t>{text}</w:t></w:r>{num}</w:p></w:{tag}>"#
                ),
            )?;
            body += &format!(r#"<w:{part}Reference w:type="default" r:id="{part}"/>"#);
        }
    }
    let [l, t, r, b] = d.paper.margins.map(tw);
    body += &format!(
        r#"<w:pgSz w:w="{}" w:h="{}" w:orient="{}"/><w:pgMar w:top="{t}" w:right="{r}" w:bottom="{b}" w:left="{l}" w:header="{}" w:footer="{}" w:gutter="0"/></w:sectPr></w:body></w:document>"#,
        tw(d.paper.w),
        tw(d.paper.h),
        if d.paper.w > d.paper.h {
            "landscape"
        } else {
            "portrait"
        },
        t / 2,
        b / 2
    );
    put(&mut z, "word/document.xml", body)?;
    let mut styles = format!(
        r#"<w:styles {NS}><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>"#
    );
    for n in 1..=9 {
        styles += &format!(
            r#"<w:style w:type="paragraph" w:styleId="Heading{n}"><w:name w:val="heading {n}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:pPr><w:keepNext/><w:outlineLvl w:val="{}"/></w:pPr></w:style>"#,
            n - 1
        )
    }
    put(&mut z, "word/styles.xml", styles + "</w:styles>")?;
    put(
        &mut z,
        "word/numbering.xml",
        format!(
            r#"<w:numbering {NS}><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="•"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="2"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="2"/></w:num></w:numbering>"#
        ),
    )?;
    put(&mut z, "word/_rels/document.xml.rels", rels(&links))?;
    put(&mut z, "[Content_Types].xml", types + "</Types>")?;
    Ok(z.finish().map_err(msg)?.into_inner())
}
fn child<'a>(n: Node<'a, 'a>, tag: &str) -> Option<Node<'a, 'a>> {
    n.children().find(|v| v.has_tag_name(tag))
}
fn att<'a>(n: Node<'a, 'a>, k: &str) -> &'a str {
    n.attributes()
        .find(|a| a.name() == k)
        .map_or("", |a| a.value())
}
fn val<'a>(n: Node<'a, 'a>, k: &str) -> &'a str {
    child(n, k).map_or("", |v| att(v, "val"))
}
fn on(v: &str) -> bool {
    !matches!(v, "false" | "off" | "none" | "0")
}
fn num(v: &str, default: f64) -> f64 {
    v.parse::<i32>().map_or(default, |n| n as f64 / 20.)
}
fn color(v: &str) -> Option<u32> {
    u32::from_str_radix(v, 16).ok().filter(|n| *n <= 0xffffff)
}
fn readfont(f: &mut Font, n: Node) {
    if let Some(font) = child(n, "rFonts") {
        let family = att(font, "ascii");
        if !family.is_empty() {
            f.family = family.into()
        }
    }
    for (k, v) in [
        ("b", &mut f.bold),
        ("i", &mut f.italic),
        ("u", &mut f.underline),
        ("strike", &mut f.strike),
    ] {
        if child(n, k).is_some() {
            *v = on(val(n, k))
        }
    }
    if let Ok(sz) = val(n, "sz").parse::<u16>() {
        f.size = (sz as f64 / 2.).clamp(4., 180.)
    }
    if let Some(c) = color(val(n, "color")) {
        f.ink = c
    }
    if let Some(sh) = child(n, "shd") {
        f.mark = color(att(sh, "fill"))
    }
    if let Some(c) = match val(n, "highlight") {
        "yellow" => Some(0xffff00),
        "green" => Some(0x00ff00),
        "cyan" => Some(0x00ffff),
        "magenta" => Some(0xff00ff),
        "red" => Some(0xff0000),
        _ => None,
    } {
        f.mark = Some(c)
    }
}
fn props(p: &mut Para, n: Node) {
    if child(n, "jc").is_some() {
        p.align = match val(n, "jc") {
            "center" => 1,
            "right" | "end" => 2,
            "both" | "distribute" => 3,
            _ => 0,
        }
    }
    if let Some(s) = child(n, "spacing") {
        p.after = num(att(s, "after"), p.after).clamp(0., 200.);
        p.before = num(att(s, "before"), p.before).clamp(0., 200.);
        if att(s, "lineRule") == "auto" || att(s, "lineRule").is_empty() {
            p.line = (num(att(s, "line"), p.line * 12.) / 12.).clamp(0.8, 4.)
        }
    }
    if let Some(s) = child(n, "ind") {
        p.indent = num(att(s, "left"), 0.);
        p.first = num(att(s, "firstLine"), 0.) - num(att(s, "hanging"), 0.)
    }
    if let Some(s) = child(n, "rPr") {
        readfont(&mut p.font, s)
    }
    if let Ok(k) = val(n, "outlineLvl").parse::<u8>()
        && k < 9
    {
        p.level = k + 1
    }
    p.page |= child(n, "pageBreakBefore").is_some() && on(val(n, "pageBreakBefore"));
}
fn part(z: &mut ZipArchive<std::fs::File>, path: &str) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    z.by_name(path)
        .map_err(msg)?
        .take(32_000_001)
        .read_to_end(&mut bytes)
        .map_err(msg)?;
    if bytes.len() > 32_000_000 {
        return Err("Parte demasiado grande".into());
    }
    Ok(bytes)
}
pub fn image(bytes: &[u8], limit: f64) -> Result<Image> {
    use gtk::gdk_pixbuf::{PixbufLoader, prelude::*};
    let l = PixbufLoader::new();
    l.connect_size_prepared(|l, w, h| {
        if w.max(h) > 2600 {
            let k = 2600. / w.max(h) as f64;
            l.set_size(
                ((w as f64 * k) as i32).max(1),
                ((h as f64 * k) as i32).max(1),
            )
        }
    });
    l.write(bytes).map_err(msg)?;
    l.close().map_err(msg)?;
    let p = l.pixbuf().ok_or("Imagen no válida")?;
    let w = (p.width() as f64 * 0.75).min(limit);
    Ok(Image {
        png: std::sync::Arc::new(p.save_to_bufferv("png", &[]).map_err(msg)?),
        w,
        h: w * p.height() as f64 / p.width() as f64,
    })
}
