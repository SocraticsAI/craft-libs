// Added by Socratics, 2026. See MODIFICATIONS.md.
//! A `w:shd` that turns shading off (`w:fill="auto"`, or `w:val="nil"`) is written back as the
//! file had it, in a run, a paragraph, a paragraph style's run properties, a cell, a table
//! style's own cell and a conditional format, and layout draws no fill where it sits, whatever a
//! style under it gives.

use std::io::{Read, Write};

use craft_wordmodel::props::{CharProps, Rgb};
use craft_wordmodel::styles::TablePart;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const OFF: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="auto"/>"#;
const NIL: &str = r#"<w:shd w:val="nil"/>"#;

fn styles() -> String {
    [
        r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:pPr><w:shd w:val="clear" w:color="auto" w:fill="EEEEEE"/></w:pPr></w:style>"#.to_string(),
        r#"<w:style w:type="character" w:styleId="Hi"><w:name w:val="Hi"/><w:rPr><w:shd w:val="clear" w:color="auto" w:fill="FFFF00"/></w:rPr></w:style>"#.to_string(),
        r#"<w:style w:type="paragraph" w:styleId="RunShade"><w:name w:val="RunShade"/><w:rPr><w:shd w:val="clear" w:color="auto" w:fill="FFFF00"/></w:rPr></w:style>"#.to_string(),
        // A paragraph style turning off its base's run shading.
        format!(r#"<w:style w:type="paragraph" w:styleId="Plain"><w:name w:val="Plain"/><w:basedOn w:val="RunShade"/><w:rPr>{NIL}</w:rPr></w:style>"#),
        r#"<w:style w:type="table" w:styleId="HdrShade"><w:name w:val="HdrShade"/><w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="D9D9D9"/></w:tcPr><w:tblStylePr w:type="firstRow"><w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="4472C4"/></w:tcPr></w:tblStylePr></w:style>"#.to_string(),
        // Its header row's shading turned off in a style based on it, and its own cell shading.
        format!(
            r#"<w:style w:type="table" w:styleId="NoHdr"><w:name w:val="NoHdr"/><w:basedOn w:val="HdrShade"/><w:tcPr>{NIL}</w:tcPr><w:tblStylePr w:type="firstRow"><w:tcPr>{OFF}</w:tcPr></w:tblStylePr></w:style>"#
        ),
        // A more specific style shading again over an off-switch higher in its chain.
        r#"<w:style w:type="paragraph" w:styleId="ReShade"><w:name w:val="ReShade"/><w:basedOn w:val="Plain"/><w:rPr><w:shd w:val="clear" w:color="auto" w:fill="00FF00"/></w:rPr></w:style>"#.to_string(),
        r#"<w:style w:type="table" w:styleId="HdrBack"><w:name w:val="HdrBack"/><w:basedOn w:val="NoHdr"/><w:tblStylePr w:type="firstRow"><w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="00B050"/></w:tcPr></w:tblStylePr></w:style>"#.to_string(),
        // The whole table's conditional format turning off its base's own cell shading.
        format!(r#"<w:style w:type="table" w:styleId="WholeOff"><w:name w:val="WholeOff"/><w:basedOn w:val="HdrShade"/><w:tblStylePr w:type="wholeTable"><w:tcPr>{OFF}</w:tcPr></w:tblStylePr></w:style>"#),
        // A conditional format's run properties turning off the style's run shading.
        format!(
            r#"<w:style w:type="table" w:styleId="CondRun"><w:name w:val="CondRun"/><w:rPr><w:shd w:val="clear" w:color="auto" w:fill="FFFF00"/></w:rPr><w:tblStylePr w:type="firstRow"><w:rPr>{OFF}</w:rPr></w:tblStylePr></w:style>"#
        ),
    ]
    .concat()
}

fn table(style: &str, cell_shd: &str, text: &str) -> String {
    format!(
        r#"<w:tbl><w:tblPr><w:tblStyle w:val="{style}"/><w:tblW w:w="0" w:type="auto"/><w:tblLook w:val="04A0" w:firstRow="1"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/>{cell_shd}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
    )
}

fn body() -> String {
    [
        format!(r#"<w:p><w:r><w:rPr><w:rStyle w:val="Hi"/>{OFF}</w:rPr><w:t>unhighlighted</w:t></w:r></w:p>"#),
        format!(r#"<w:p><w:pPr><w:pStyle w:val="RunShade"/></w:pPr><w:r><w:rPr>{OFF}</w:rPr><w:t>run unshaded</w:t></w:r></w:p>"#),
        format!(r#"<w:p><w:pPr>{OFF}</w:pPr><w:r><w:t>normal unshaded</w:t></w:r></w:p>"#),
        r#"<w:p><w:pPr><w:pStyle w:val="Plain"/></w:pPr><w:r><w:t>style unshaded</w:t></w:r></w:p>"#.to_string(),
        table("HdrShade", OFF, "cell unshaded"),
        table("NoHdr", "", "styles unshaded"),
        table("CondRun", "", "conditional run unshaded"),
    ]
    .concat()
}

fn docx() -> Vec<u8> {
    package(&styles(), &body())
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

/// The text before `text` back to the start of its paragraph (or of `from` for a table).
fn before<'a>(xml: &'a str, from: &str, text: &str) -> &'a str {
    let at = xml.find(text).unwrap_or_else(|| panic!("no {text}"));
    &xml[xml[..at].rfind(from).unwrap()..at]
}

fn style_xml<'a>(styles: &'a str, id: &str) -> &'a str {
    let from = styles.find(&format!(r#"w:styleId="{id}""#)).unwrap();
    &styles[from..from + styles[from..].find("</w:style>").unwrap()]
}

fn check(out: &[u8]) {
    let document = part(out, "word/document.xml");
    for (text, from) in [("unhighlighted", "<w:p>"), ("run unshaded", "<w:p>"), ("normal unshaded", "<w:p>"), ("cell unshaded", "<w:tbl>")] {
        let xml = before(&document, from, text);
        assert!(xml.contains(OFF), "{text}: {xml}");
    }
    let styles = part(out, "word/styles.xml");
    assert!(style_xml(&styles, "Plain").contains(NIL), "{}", style_xml(&styles, "Plain"));
    let no_hdr = style_xml(&styles, "NoHdr");
    let (own, cond) = no_hdr.split_at(no_hdr.find("<w:tblStylePr").expect("its conditional format stays"));
    assert!(own.contains(NIL), "{no_hdr}");
    assert!(cond.contains(r#"w:type="firstRow""#) && cond.contains(OFF), "{no_hdr}");
    let cond_run = style_xml(&styles, "CondRun");
    let cond_run = &cond_run[cond_run.find("<w:tblStylePr").expect("its conditional format stays")..];
    assert!(cond_run.contains("<w:rPr>") && cond_run.contains(OFF), "{cond_run}");
}

#[test]
fn shading_turned_off_survives_two_saves() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    for _ in 0..2 {
        let out = craft_docx::write(&doc).unwrap();
        check(&out);
        doc = craft_docx::read(&out).unwrap();
    }
}

#[test]
fn layout_draws_no_fill_where_shading_is_turned_off() {
    let doc = craft_docx::read(&docx()).unwrap();
    let paras: Vec<_> = doc.body.iter().filter_map(|b| b.as_para()).collect();
    let run = |i: usize| doc.styles.resolve_char(paras[i].props.style.as_deref(), &paras[i].runs[0].props).shading;
    assert_eq!(run(0), None, "a run over its character style");
    assert_eq!(run(1), None, "a run over its paragraph style's run shading");
    assert_eq!(doc.styles.resolve_para(&paras[2].props).shading, None, "a paragraph over Normal's");
    assert_eq!(run(3), None, "a paragraph style over its base's run shading");
    // Without the off-switch they would be shaded.
    assert_eq!(doc.styles.resolve_char(Some("RunShade"), &CharProps::default()).shading, Some(Rgb(0xFF, 0xFF, 0)));
    assert_eq!(doc.styles.resolve_para(&Default::default()).shading, Some(Rgb(0xEE, 0xEE, 0xEE)), "Normal's");

    let tables: Vec<_> = doc.body.iter().filter_map(|b| b.as_table()).collect();
    let cell = &tables[0].rows[0].cells[0].props;
    assert_eq!(cell.shading, None);
    assert!(cell.live_shading_off().is_some(), "the cell turns off what its style gives");
    let no_hdr = doc.styles.table_style("NoHdr").unwrap();
    assert_eq!(no_hdr.parts.fill, None, "its own shading turned off over its base's");
    assert!(no_hdr.parts.part_shading_off.contains_key(&TablePart::FirstRow), "its header row's turned off");
    assert_eq!(doc.styles.table_style("HdrShade").unwrap().parts.fill, Some(Rgb(0xD9, 0xD9, 0xD9)));
}

#[test]
fn setting_shading_drops_the_off_switch() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let block = std::sync::Arc::make_mut(&mut doc.body[0]);
    let craft_wordmodel::Block::Para(p) = block else { panic!("a paragraph") };
    p.runs[0].props.overlay(&CharProps { shading: Some(Rgb(1, 2, 3)), ..CharProps::default() });
    assert_eq!(p.runs[0].props.shading_off, None);
    let out = craft_docx::write(&doc).unwrap();
    let xml = before(&part(&out, "word/document.xml"), "<w:p>", "unhighlighted").to_string();
    assert!(xml.contains(r#"w:fill="010203""#) && !xml.contains(r#"w:fill="auto""#), "{xml}");
}

#[test]
fn style_chains_turn_shading_off_and_on_again() {
    let doc = craft_docx::read(&docx()).unwrap();
    // RunShade shades, Plain turns it off, ReShade shades again.
    assert_eq!(doc.styles.resolve_char(Some("Plain"), &CharProps::default()).shading, None);
    assert_eq!(doc.styles.resolve_char(Some("ReShade"), &CharProps::default()).shading, Some(Rgb(0, 0xFF, 0)));
    // HdrShade shades its header row, NoHdr turns it off, HdrBack shades it again.
    let no_hdr = doc.styles.table_style("NoHdr").unwrap();
    assert_eq!(no_hdr.parts.part(TablePart::FirstRow).fill, None, "no fill beside the off-switch");
    let back = doc.styles.table_style("HdrBack").unwrap();
    assert!(!back.parts.part_shading_off.contains_key(&TablePart::FirstRow), "the base's off-switch goes");
    assert_eq!(back.parts.part(TablePart::FirstRow).fill, Some(Rgb(0, 0xB0, 0x50)));
    // The whole table's format turned off: not the base's own cell shading either.
    assert_eq!(doc.styles.table_style("WholeOff").unwrap().parts.fill, None);
    // A conditional format's run properties turn off the style's run shading.
    let cond = doc.styles.table_style("CondRun").unwrap();
    assert_eq!(cond.chr.shading, Some(Rgb(0xFF, 0xFF, 0)));
    let header_run = cond.chr.clone().overlaid(&cond.parts.part(TablePart::FirstRow).chr);
    assert_eq!(header_run.shading, None);
    assert!(header_run.live_shading_off().is_some());
}

#[test]
fn unknown_attributes_and_patterns_are_not_written_into_an_off_switch() {
    let styles = r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:pPr><w:shd w:val="clear" w:color="auto" w:fill="EEEEEE"/></w:pPr></w:style>"#;
    let body = r#"<w:p><w:r><w:rPr><w:shd xmlns:x="urn:example:unknown" w:val="clear" w:color="auto" w:fill="auto" x:tag="1"/></w:rPr><w:t>unknown</w:t></w:r></w:p><w:p><w:pPr><w:shd w:val="pct20" w:color="auto" w:fill="auto"/></w:pPr><w:r><w:t>pattern</w:t></w:r></w:p>"#;
    let doc = craft_docx::read(&package(styles, body)).unwrap();
    let paras: Vec<_> = doc.body.iter().filter_map(|b| b.as_para()).collect();
    let off = paras[0].runs[0].props.shading_off.as_deref().expect("still an off-switch");
    assert!(off.attrs.iter().all(|(k, _)| k.starts_with("w:")), "{off:?}");
    // A pattern over an automatic fill is drawn in Word: not an off-switch (read as before).
    assert_eq!(paras[1].props.shading_off, None);
    assert_eq!(doc.styles.resolve_para(&paras[1].props).shading, Some(Rgb(0xEE, 0xEE, 0xEE)));
    let out = craft_docx::write(&doc).unwrap();
    let document = part(&out, "word/document.xml");
    assert!(!document.contains("?:") && !document.contains("x:tag"), "{document}");
    assert!(document.contains(r#"<w:shd w:val="clear" w:color="auto" w:fill="auto"/>"#), "{document}");
    craft_docx::read(&out).expect("the saved file reads");
}
