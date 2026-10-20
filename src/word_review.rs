use super::*;
use crate::revisions::{By, Change, Post, Thread};
use std::ops::Range;
const W15: &str = "http://schemas.microsoft.com/office/word/2012/wordml";
fn who(n: Node) -> By {
    By {
        author: att(n, "author").into(),
        date: att(n, "date").into(),
    }
}
fn attrs(by: &By) -> String {
    format!(
        r#"w:author="{}" w:date="{}""#,
        esc(&by.author),
        esc(&by.date)
    )
}
pub(super) fn write(
    d: &Doc,
    z: &mut ZipWriter<Cursor<Vec<u8>>>,
    links: &mut String,
    types: &mut String,
) -> Result<()> {
    if d.review.comments.is_empty() {
        return Ok(());
    }
    let mut body = format!(
        r#"<w:comments {NS} xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml">"#
    );
    let mut extra = format!(r#"<w15:commentsEx xmlns:w15="{W15}">"#);
    let mut id = 0;
    for thread in &d.review.comments {
        let root = id + 1;
        for (i, post) in thread.posts.iter().enumerate() {
            let para = id + 1;
            body += &format!(
                r#"<w:comment w:id="{id}" {}><w:p w14:paraId="{para:08X}"><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:comment>"#,
                attrs(&post.by),
                esc(&post.text).replace('\n', r#"</w:t><w:br/><w:t xml:space="preserve">"#)
            );
            let parent = if i == 0 {
                String::new()
            } else {
                format!(r#" w15:paraIdParent="{root:08X}""#)
            };
            extra += &format!(
                r#"<w15:commentEx w15:paraId="{para:08X}"{parent} w15:done="{}"/>"#,
                u8::from(thread.resolved)
            );
            id += 1
        }
    }
    put(z, "word/comments.xml", body + "</w:comments>")?;
    put(z, "word/commentsExtended.xml", extra + "</w15:commentsEx>")?;
    *links += &rel("comments", "comments", "comments.xml");
    *links += r#"<Relationship Id="commentsEx" Type="http://schemas.microsoft.com/office/2011/relationships/commentsExtended" Target="commentsExtended.xml"/>"#;
    *types += r#"<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/><Override PartName="/word/commentsExtended.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.commentsExtended+xml"/>"#;
    Ok(())
}
