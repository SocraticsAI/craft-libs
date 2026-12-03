// Added by Socratics, 2026. See MODIFICATIONS.md.
//! A `w:tblCellMar` that leaves sides out (an empty one, as Google Docs writes in its table
//! styles) is written back with only the sides it gives, in table styles and tables; the sides it
//! leaves out keep inheriting, for layout as in Word.

use std::collections::BTreeMap;
use std::io::{Read, Write};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Google Docs' table styles: a default style with 100-twip margins, and one per table based on
/// it with an empty `w:tblCellMar`.
const STYLES: &str = r#"<w:style w:type="table" w:styleId="TableNormal" w:default="1"><w:name w:val="TableNormal"/><w:tblPr><w:tblCellMar><w:top w:w="100.0" w:type="dxa"/><w:left w:w="100.0" w:type="dxa"/><w:bottom w:w="100.0" w:type="dxa"/><w:right w:w="100.0" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>
<w:style w:type="paragraph" w:styleId="Normal" w:default="1"><w:name w:val="normal"/></w:style>
<w:style w:type="table" w:styleId="Table1"><w:basedOn w:val="TableNormal"/><w:tblPr><w:tblStyleRowBandSize w:val="1"/><w:tblStyleColBandSize w:val="1"/><w:tblCellMar/></w:tblPr></w:style>
<w:style w:type="table" w:styleId="Table2"><w:basedOn w:val="TableNormal"/><w:tblPr><w:tblCellMar><w:left w:w="200" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>"#;

fn table(style: &str, tbl_cell_mar: &str, tc_mar: &str, text: &str) -> String {
    format!(
        r#"<w:tbl><w:tblPr><w:tblStyle w:val="{style}"/><w:tblW w:w="0" w:type="auto"/>{tbl_cell_mar}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/>{tc_mar}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
    )
}

fn body() -> String {
    [
        table("Table1", "", "", "empty style margins"),
        table("Table2", "", "", "partial style margins"),
        table(
            "Table1",
            r#"<w:tblCellMar><w:left w:w="144" w:type="dxa"/></w:tblCellMar>"#,
            r#"<w:tcMar><w:bottom w:w="60" w:type="dxa"/></w:tcMar>"#,
            "partial table margins",
        ),
        // A tracked table property change whose old margins leave sides out, and a row's own
        // partial margins.
        format!(
            r#"<w:tbl><w:tblPr><w:tblStyle w:val="Table1"/><w:tblW w:w="0" w:type="auto"/><w:tblPrChange w:id="1" w:author="A" w:date="2026-01-01T00:00:00Z"><w:tblPr><w:tblStyle w:val="Table1"/><w:tblW w:w="0" w:type="auto"/>{OLD_MAR}</w:tblPr></w:tblPrChange></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tblPrEx>{ROW_MAR}</w:tblPrEx><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>tracked and row margins</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
        ),
    ]
    .concat()
}

const OLD_MAR: &str = r#"<w:tblCellMar><w:right w:w="300" w:type="dxa"/></w:tblCellMar>"#;
const ROW_MAR: &str = r#"<w:tblCellMar><w:top w:w="80" w:type="dxa"/></w:tblCellMar>"#;

fn docx() -> Vec<u8> {
    package(STYLES, &body())
}

fn package(styles: &str, body: &str) -> Vec<u8> {
    let root = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
    let document = format!(r#"<w:document xmlns:w="{W}"><w:body>{body}<w:sectPr/></w:body></w:document>"#);
    let styles = format!(r#"<w:styles xmlns:w="{W}">{styles}</w:styles>"#);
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

/// The sides of the `tag` element in `xml` (its first one): side name → `w:w` in twips.
fn sides(xml: &str, tag: &str) -> BTreeMap<String, u32> {
    let open = xml.find(&format!("<{tag}")).unwrap_or_else(|| panic!("no {tag} in {xml}"));
    let rest = &xml[open..];
    let body = if rest[..rest.find('>').unwrap()].ends_with('/') { "" } else { &rest[..rest.find(&format!("</{tag}>")).unwrap()] };
    let mut out = BTreeMap::new();
    for side in ["top", "left", "bottom", "right", "start", "end"] {
        if let Some(at) = body.find(&format!("<w:{side} ")) {
            let w = &body[at..];
            let v = &w[w.find("w:w=\"").unwrap() + 5..];
            out.insert(side.to_string(), v[..v.find('"').unwrap()].parse::<f32>().unwrap() as u32);
        }
    }
    out
}

/// The text from `start` to the first `end` after it.
fn region<'a>(xml: &'a str, start: &str, end: &str) -> &'a str {
    let from = xml.find(start).unwrap_or_else(|| panic!("{start} not in {xml}"));
    &xml[from..from + xml[from..].find(end).unwrap()]
}

fn map(pairs: &[(&str, u32)]) -> BTreeMap<String, u32> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

fn check(out: &[u8]) {
    let styles = part(out, "word/styles.xml");
    let normal = region(&styles, r#"w:styleId="TableNormal""#, "</w:style>");
    assert_eq!(sides(normal, "w:tblCellMar"), map(&[("top", 100), ("left", 100), ("bottom", 100), ("right", 100)]));
    let empty = region(&styles, r#"w:styleId="Table1""#, "</w:style>");
    assert_eq!(sides(empty, "w:tblCellMar"), map(&[]), "the empty one stays empty: {empty}");
    let partial = region(&styles, r#"w:styleId="Table2""#, "</w:style>");
    assert_eq!(sides(partial, "w:tblCellMar"), map(&[("left", 200)]), "{partial}");

    let document = part(out, "word/document.xml");
    let table = region(&document, "<w:tbl>", "partial table margins");
    let table = &table[table.rfind("<w:tbl>").unwrap()..];
    assert_eq!(sides(table, "w:tblCellMar"), map(&[("left", 144)]), "{table}");
    assert_eq!(sides(table, "w:tcMar"), map(&[("bottom", 60)]), "{table}");
    let tracked = region(&document, "<w:tblPrChange", "</w:tblPrChange>");
    assert_eq!(sides(tracked, "w:tblCellMar"), map(&[("right", 300)]), "{tracked}");
    let row = region(&document, "<w:tblPrEx", "</w:tblPrEx>");
    assert_eq!(sides(row, "w:tblCellMar"), map(&[("top", 80)]), "{row}");
}

fn tables(doc: &mut craft_wordmodel::Document) -> Vec<&mut craft_wordmodel::Table> {
    doc.body
        .iter_mut()
        .filter_map(|b| match std::sync::Arc::make_mut(b) {
            craft_wordmodel::Block::Table(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[test]
fn partial_cell_margins_survive_two_saves() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    for _ in 0..2 {
        let out = craft_docx::write(&doc).unwrap();
        check(&out);
        doc = craft_docx::read(&out).unwrap();
    }
}

#[test]
fn layout_gets_the_inherited_sides() {
    let doc = craft_docx::read(&docx()).unwrap();
    // 100 twips = 5 pt.
    assert_eq!(doc.styles.table_style("Table1").unwrap().parts.cell_margins, Some([5.0; 4]), "an empty one inherits every side");
    assert_eq!(doc.styles.table_style("Table2").unwrap().parts.cell_margins, Some([5.0, 10.0, 5.0, 5.0]));
    let tables: Vec<_> = doc.body.iter().filter_map(|b| b.as_table()).collect();
    assert_eq!(tables[2].props.cell_margins, Some([5.0, 7.2, 5.0, 5.0]), "the table's own side over its style's");
}

#[test]
fn edited_table_margins_are_written_whole() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let block = doc.body.iter_mut().filter(|b| b.as_table().is_some()).nth(2).unwrap();
    let craft_wordmodel::Block::Table(t) = std::sync::Arc::make_mut(block) else { panic!("a table") };
    t.props.cell_margins = Some([1.0, 2.0, 3.0, 4.0]);
    let out = craft_docx::write(&doc).unwrap();
    let document = part(&out, "word/document.xml");
    let table = region(&document, "<w:tbl>", "partial table margins");
    let table = &table[table.rfind("<w:tbl>").unwrap()..];
    assert_eq!(sides(table, "w:tblCellMar"), map(&[("top", 20), ("left", 40), ("bottom", 60), ("right", 80)]));
}

#[test]
fn a_rows_and_a_tracked_changes_partial_margins_inherit_the_tables() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let t = tables(&mut doc).remove(3);
    // 80 twips = 4 pt over the table's (its style's) 5 pt.
    assert_eq!(t.rows[0].props.exceptions.as_ref().unwrap().cell_margins, Some([4.0, 5.0, 5.0, 5.0]));
    assert_eq!(t.props.fmt_change.as_ref().unwrap().old.cell_margins, Some([5.0, 5.0, 5.0, 15.0]));
}

#[test]
fn a_restyled_table_writes_the_margins_it_shows() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    // As the app's table style commands do: only the style changes.
    let t = tables(&mut doc).remove(2);
    t.props.style = Some("Table2".into());
    assert_eq!(t.props.cell_margins, Some([5.0, 7.2, 5.0, 5.0]), "what the app shows");
    let out = craft_docx::write(&doc).unwrap();
    let document = part(&out, "word/document.xml");
    let table = region(&document, "<w:tbl>", "partial table margins");
    let table = &table[table.rfind("<w:tbl>").unwrap()..];
    assert_eq!(sides(table, "w:tblCellMar"), map(&[("top", 100), ("left", 144), ("bottom", 100), ("right", 100)]));
    let reopened = craft_docx::read(&out).unwrap();
    let t = reopened.body.iter().filter_map(|b| b.as_table()).nth(2).unwrap();
    assert_eq!(t.props.cell_margins, Some([5.0, 7.2, 5.0, 5.0]), "the same after reopening");
}

#[test]
fn stale_partial_margins_make_no_difference_to_equality() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let t = tables(&mut doc).remove(2);
    let without = craft_wordmodel::props::TableProps { partial_cell_margins: None, ..t.props.clone() };
    assert_ne!(t.props, without, "partial sides that are written make a difference");
    t.props.style = Some("Table2".into());
    let without = craft_wordmodel::props::TableProps { partial_cell_margins: None, ..t.props.clone() };
    assert_eq!(t.props, without, "restyled, they no longer do");
}

#[test]
fn sides_no_style_gives_follow_the_files_default() {
    let normal = r#"<w:style w:type="paragraph" w:styleId="Normal" w:default="1"><w:name w:val="normal"/></w:style>"#;
    let x = r#"<w:style w:type="table" w:styleId="X"><w:name w:val="X"/><w:tblPr><w:tblCellMar><w:left w:w="200" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style>"#;
    let plain = r#"<w:style w:type="table" w:styleId="Plain" w:default="1"><w:name w:val="Plain"/></w:style>"#;
    let body = table("X", "", "", "x");
    // No default table style: none, as Word gives a table there.
    let doc = craft_docx::read(&package(&[normal, x].concat(), &body)).unwrap();
    assert_eq!(doc.styles.table_style("X").unwrap().parts.cell_margins, Some([0.0, 10.0, 0.0, 0.0]));
    // With one: Word's 0.08" left and right.
    let doc = craft_docx::read(&package(&[normal, plain, x].concat(), &body)).unwrap();
    assert_eq!(doc.styles.table_style("X").unwrap().parts.cell_margins, Some([0.0, 10.0, 0.0, 5.4]));
}
