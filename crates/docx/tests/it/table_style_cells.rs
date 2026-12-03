// Added by Socratics, 2026. See MODIFICATIONS.md.
//! A table style's own cell formatting (`w:style/w:tcPr`: vertical alignment, cell borders,
//! cell margins, shading) and its conditional formats' table properties
//! (`w:tblStylePr/w:tblPr/w:tblCellMar`) are written back as the file had them; layout takes the
//! style's own shading and vertical alignment.

use std::collections::BTreeMap;
use std::io::{Read, Write};

use craft_wordmodel::props::{Rgb, VAlign};
use craft_wordmodel::styles::TablePart;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const VALIGN: &str = r#"<w:vAlign w:val="center"/>"#;
const TC_BORDER: &str = r#"<w:top w:val="single" w:sz="12" w:space="0" w:color="FF0000"/>"#;
const TC_MAR_LEFT: &str = r#"<w:left w:w="400" w:type="dxa"/>"#;
/// Word's built-in Medium Grid 1 Accent 1: every cell shaded in a theme colour.
const SHADING: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="D3DFEE" w:themeFill="accent1" w:themeFillTint="3F"/>"#;
const FULL_MAR: &str = r#"<w:tblCellMar><w:top w:w="40" w:type="dxa"/><w:left w:w="400" w:type="dxa"/><w:bottom w:w="40" w:type="dxa"/><w:right w:w="400" w:type="dxa"/></w:tblCellMar>"#;

fn style(id: &str, body: &str) -> String {
    format!(r#"<w:style w:type="table" w:customStyle="1" w:styleId="{id}"><w:name w:val="{id}"/><w:basedOn w:val="TableGrid"/>{body}</w:style>"#)
}

fn styles() -> String {
    [
        r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>"#.to_string(),
        r#"<w:style w:type="table" w:styleId="TableGrid"><w:name w:val="Table Grid"/><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:tblBorders></w:tblPr></w:style>"#.to_string(),
        style("VA", &format!("<w:tcPr>{VALIGN}</w:tcPr>")),
        style("TB", &format!("<w:tcPr><w:tcBorders>{TC_BORDER}</w:tcBorders></w:tcPr>")),
        style("TcMar", &format!("<w:tcPr><w:tcMar>{TC_MAR_LEFT}</w:tcMar></w:tcPr>")),
        style("Shaded", &format!("<w:tcPr>{SHADING}</w:tcPr>")),
        style("CF", &format!(r#"<w:tblStylePr w:type="firstRow"><w:tblPr>{FULL_MAR}</w:tblPr></w:tblStylePr>"#)),
        style("CondMar", &format!(r#"<w:tblStylePr w:type="firstRow"><w:tblPr><w:tblCellMar>{TC_MAR_LEFT}</w:tblCellMar></w:tblPr></w:tblStylePr>"#)),
        // Based on one with its own cell formatting: inherits it.
        r#"<w:style w:type="table" w:customStyle="1" w:styleId="VAChild"><w:name w:val="VAChild"/><w:basedOn w:val="VA"/></w:style>"#.to_string(),
    ]
    .concat()
}

fn body() -> String {
    ["VA", "TB", "TcMar", "Shaded", "CF", "CondMar", "VAChild"]
        .iter()
        .map(|id| {
            format!(
                r#"<w:tbl><w:tblPr><w:tblStyle w:val="{id}"/><w:tblW w:w="0" w:type="auto"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>{id}</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
            )
        })
        .collect()
}

fn docx() -> Vec<u8> {
    let root = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
    let document = format!(r#"<w:document xmlns:w="{W}"><w:body>{}<w:sectPr/></w:body></w:document>"#, body());
    let styles = format!(r#"<w:styles xmlns:w="{W}">{}</w:styles>"#, styles());
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, xml) in [
        ("_rels/.rels", root.to_string()),
        ("word/document.xml", document),
        ("word/_rels/document.xml.rels", rels.to_string()),
        ("word/styles.xml", styles),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// The style `id`'s definition in `styles`.
fn style_xml<'a>(styles: &'a str, id: &str) -> &'a str {
    let from = styles.find(&format!(r#"w:styleId="{id}""#)).unwrap_or_else(|| panic!("no {id}"));
    &styles[from..from + styles[from..].find("</w:style>").unwrap()]
}

type Attrs = BTreeMap<String, String>;

/// The attributes of each `<tag …>` in `xml`.
fn elements(xml: &str, tag: &str) -> Vec<Attrs> {
    let open = format!("<{tag} ");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find(&open) {
        let from = at + open.len();
        let end = from + rest[from..].find('>').unwrap();
        let mut attrs = Attrs::new();
        let mut text = rest[from..end].trim_end_matches('/');
        while let Some(eq) = text.find("=\"") {
            let value_end = eq + 2 + text[eq + 2..].find('"').unwrap();
            attrs.insert(text[..eq].trim().to_string(), text[eq + 2..value_end].to_string());
            text = &text[value_end + 1..];
        }
        out.push(attrs);
        rest = &rest[end..];
    }
    out
}

/// `xml` has the element `snippet` is, with exactly its attributes, inside `within` (a tag).
fn assert_kept_in(xml: &str, within: &str, snippet: &str, what: &str) {
    let open = xml.find(&format!("<{within}")).unwrap_or_else(|| panic!("{what}: no {within} in {xml}"));
    let close = xml[open..].find(&format!("</{within}>")).map_or(xml.len(), |c| open + c);
    let scope = &xml[open..close];
    let tag = &snippet[1..snippet.find(' ').unwrap()];
    let attrs = elements(snippet, tag).remove(0);
    assert!(elements(scope, tag).contains(&attrs), "{what}: {snippet} not kept in {within}: {scope}");
}

fn check(out: &[u8]) {
    let styles = part(out, "word/styles.xml");
    let s = |id| style_xml(&styles, id);
    assert_kept_in(s("VA"), "w:tcPr", VALIGN, "vertical alignment");
    assert_kept_in(s("TB"), "w:tcBorders", TC_BORDER, "cell borders");
    assert_kept_in(s("TcMar"), "w:tcMar", TC_MAR_LEFT, "cell margins");
    assert_eq!(elements(s("TcMar"), "w:top").len(), 0, "no side added: {}", s("TcMar"));
    assert_kept_in(s("Shaded"), "w:tcPr", SHADING, "shading");
    assert!(!s("Shaded").contains("w:tblStylePr"), "the style's own shading stays its own: {}", s("Shaded"));
    let cf = s("CF");
    let cf = &cf[cf.find(r#"<w:tblStylePr w:type="firstRow">"#).unwrap_or_else(|| panic!("no firstRow: {cf}"))..];
    for side in [
        r#"<w:top w:w="40" w:type="dxa"/>"#,
        r#"<w:left w:w="400" w:type="dxa"/>"#,
        r#"<w:bottom w:w="40" w:type="dxa"/>"#,
        r#"<w:right w:w="400" w:type="dxa"/>"#,
    ] {
        assert_kept_in(cf, "w:tblCellMar", side, "conditional margins");
    }
    let cond = s("CondMar");
    assert_kept_in(cond, "w:tblCellMar", TC_MAR_LEFT, "partial conditional margins");
    assert_eq!(elements(cond, "w:top").len(), 0, "no side added: {cond}");
}

#[test]
fn a_table_styles_own_cell_and_conditional_table_properties_survive_two_saves() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    for _ in 0..2 {
        let out = craft_docx::write(&doc).unwrap();
        check(&out);
        doc = craft_docx::read(&out).unwrap();
    }
}

#[test]
fn layout_gets_a_table_styles_own_shading_and_vertical_alignment() {
    let doc = craft_docx::read(&docx()).unwrap();
    let whole_v = |id: &str| doc.styles.table_style(id).unwrap().parts.part(TablePart::WholeTable).v_align;
    assert_eq!(whole_v("VA"), Some(VAlign::Center));
    assert_eq!(whole_v("VAChild"), Some(VAlign::Center), "inherited through based-on");
    assert_eq!(whole_v("TB"), None);
    assert_eq!(doc.styles.table_style("Shaded").unwrap().parts.fill, Some(Rgb(0xD3, 0xDF, 0xEE)));
    assert_eq!(doc.styles.table_style("VA").unwrap().parts.fill, None);
}

#[test]
fn table_styles_without_them_are_written_as_before() {
    let doc = craft_docx::read(&docx()).unwrap();
    let grid = doc.styles.get("TableGrid").unwrap().table.as_ref().unwrap();
    assert_eq!(grid.cell, None);
    assert!(grid.part_cell_margins.is_empty());
    let out = craft_docx::write(&doc).unwrap();
    let styles = part(&out, "word/styles.xml");
    let grid = style_xml(&styles, "TableGrid");
    assert!(!grid.contains("w:tcPr") && !grid.contains("w:tblStylePr"), "{grid}");
}
