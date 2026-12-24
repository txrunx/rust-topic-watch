//! What reading whole websites needs: their lists of pages, addresses and links.

use ego_tree::iter::Edge;
use reqwest::Url;
use scraper::{node::Element, ElementRef, Html, Node, Selector};

/// Real pages stay far below this; deeper ones are made to waste time.
const MAX_DEPTH: usize = 2000;

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn parse(html: &str) -> Result<Html, String> {
    let document = Html::parse_document(html);
    let mut depth = 0usize;
    for edge in document.tree.root().traverse() {
        match edge { Edge::Open(_) => depth += 1, Edge::Close(_) => depth -= 1 }
        if depth > MAX_DEPTH { return Err("The page is nested too deeply to read".into()) }
    }
    Ok(document)
}

/// Addresses in a page can be short, like "../shoes".
pub fn base(document: &Html, url: &Url) -> Url {
    Selector::parse("base[href]").ok().and_then(|s| document.select(&s).next()).and_then(|b| url.join(b.attr("href")?).ok()).unwrap_or_else(|| url.clone())
}

/// The text of an element with spaces between its parts, without scripts.
pub fn shown_text(element: ElementRef<'_>) -> String {
    let mut out = String::new();
    let mut hidden = 0usize;
    for edge in element.traverse() {
        match edge {
            Edge::Open(n) => match n.value() {
                Node::Element(e) if is_never_text(e) => hidden += 1,
                Node::Text(t) if hidden == 0 => out.push_str(t),
                Node::Element(e) if is_block(e.name()) => out.push(' '),
                _ => {}
            },
            Edge::Close(n) => if n.value().as_element().is_some_and(is_never_text) { hidden -= 1 },
        }
    }
    out
}

pub fn is_never_text(e: &Element) -> bool {
    matches!(e.name(), "script" | "style" | "noscript" | "template" | "head" | "svg" | "iframe" | "select" | "button" | "input" | "textarea" | "canvas" | "object" | "video" | "audio")
        || e.attr("hidden").is_some() || e.attr("aria-hidden") == Some("true")
        || e.attr("style").is_some_and(|s| s.replace(' ', "").to_lowercase().contains("display:none"))
}

pub fn is_block(name: &str) -> bool {
    matches!(name, "address" | "article" | "aside" | "blockquote" | "br" | "dd" | "details" | "div" | "dl" | "dt" | "fieldset" | "figcaption" | "figure" | "footer" | "form" | "h1" | "h2" | "h3"
        | "h4" | "h5" | "h6" | "header" | "hr" | "li" | "main" | "nav" | "ol" | "p" | "pre" | "section" | "summary" | "table" | "td" | "th" | "tr" | "ul")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_nesting_is_refused() {
        assert!(parse(&"<div>".repeat(5000)).is_err());
    }
}
