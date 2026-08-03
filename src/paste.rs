use super::*;
use ego_tree::iter::Edge;
use scraper::{Html, Node};

pub async fn rich(cb: &gdk::Clipboard) -> Option<State> {
    let (stream, _) = cb
        .read_future(&["text/html"], glib::Priority::DEFAULT)
        .await
        .ok()?;
    let mut bytes = vec![];
    loop {
        let chunk = stream
            .read_bytes_future(65536, glib::Priority::DEFAULT)
            .await
            .ok()?;
        if chunk.is_empty() {
            break;
        }
        if bytes.len() + chunk.len() > 2_000_000 {
            return None;
        }
        bytes.extend_from_slice(chunk.as_ref())
    }
    let html = std::str::from_utf8(&bytes).ok()?.trim_matches('\0');
    let html = html
        .split_once("<!--StartFragment-->")
        .map_or(html, |(_, s)| {
            s.split("<!--EndFragment-->").next().unwrap_or(s)
        });
    parse(html)
}
