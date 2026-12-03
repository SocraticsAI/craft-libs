// Added by Socratics, 2026. See MODIFICATIONS.md.
//! Theme fonts and colours a file names (`w:asciiTheme`, `w:themeColor`, `w:themeFill`…) are
//! written back as the file had them, in the document defaults, styles and the body, while the
//! value they gave is unchanged; an edit that sets the font or colour drops them.

use std::collections::BTreeMap;
use std::io::{Read, Write};

use craft_wordmodel::props::{CharProps, Rgb, TextColor};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

const THEME: &str = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office Theme"><a:themeElements><a:clrScheme name="Office"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F497D"/></a:dk2><a:lt2><a:srgbClr val="EEECE1"/></a:lt2><a:accent1><a:srgbClr val="4F81BD"/></a:accent1><a:accent2><a:srgbClr val="C0504D"/></a:accent2><a:accent3><a:srgbClr val="9BBB59"/></a:accent3><a:accent4><a:srgbClr val="8064A2"/></a:accent4><a:accent5><a:srgbClr val="4BACC6"/></a:accent5><a:accent6><a:srgbClr val="F79646"/></a:accent6><a:hlink><a:srgbClr val="0000FF"/></a:hlink><a:folHlink><a:srgbClr val="800080"/></a:folHlink></a:clrScheme><a:fontScheme name="Office"><a:majorFont><a:latin typeface="Cambria"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="Office"><a:fillStyleLst/><a:lnStyleLst/><a:effectStyleLst/><a:bgFillStyleLst/></a:fmtScheme></a:themeElements></a:theme>"#;

const DEFAULT_FONTS: &str =
    r#"<w:rFonts w:asciiTheme="minorHAnsi" w:eastAsiaTheme="minorEastAsia" w:hAnsiTheme="minorHAnsi" w:cstheme="minorBidi"/>"#;
const DEFAULT_COLOR: &str = r#"<w:color w:val="000000" w:themeColor="text1"/>"#;
const HEADING_FONTS: &str =
    r#"<w:rFonts w:ascii="Cambria" w:asciiTheme="majorHAnsi" w:eastAsiaTheme="majorEastAsia" w:hAnsiTheme="majorHAnsi" w:cstheme="majorBidi"/>"#;
const HEADING_COLOR: &str = r#"<w:color w:val="365F91" w:themeColor="accent1" w:themeShade="BF"/>"#;
const HEADING_BORDER: &str = r#"<w:bottom w:val="single" w:sz="8" w:space="4" w:color="4F81BD" w:themeColor="accent1"/>"#;
const HEADING_SHADING: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="DBE5F1" w:themeFill="accent1" w:themeFillTint="33"/>"#;
const RUN_FONTS: &str = r#"<w:rFonts w:eastAsiaTheme="minorEastAsia"/>"#;
const RUN_COLOR: &str = r#"<w:color w:val="943634" w:themeColor="accent2" w:themeShade="BF"/>"#;
const RUN_UNDERLINE: &str = r#"<w:u w:val="single" w:color="9BBB59" w:themeColor="accent3"/>"#;
const RUN_SHADING: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="E5DFEC" w:themeFill="accent4" w:themeFillTint="33"/>"#;
/// Lower-case hex, written back as it was.
const LOWER_COLOR: &str = r#"<w:color w:val="365f91" w:themeColor="accent1" w:themeShade="bf"/>"#;
/// A theme underline colour with no fixed colour beside it: none is added.
const BARE_UNDERLINE: &str = r#"<w:u w:val="double" w:themeColor="accent3"/>"#;
/// A character style's theme colour.
const STYLE_COLOR: &str = r#"<w:color w:val="76923C" w:themeColor="accent3" w:themeShade="BF"/>"#;
const RUN_BORDER: &str = r#"<w:bdr w:val="single" w:sz="4" w:space="0" w:color="4BACC6" w:themeColor="accent5"/>"#;
const CELL_SHADING: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="FDE9D9" w:themeFill="accent6" w:themeFillTint="33"/>"#;
const CELL_BORDER: &str = r#"<w:top w:val="single" w:sz="4" w:space="0" w:color="F79646" w:themeColor="accent6"/>"#;
const TABLE_BORDER: &str = r#"<w:top w:val="single" w:sz="8" w:space="0" w:color="1F497D" w:themeColor="text2"/>"#;
const STYLE_HEADER_FILL: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="4F81BD" w:themeFill="accent1"/>"#;
const STYLE_HEADER_BORDER: &str = r#"<w:bottom w:val="single" w:sz="8" w:space="0" w:color="4F81BD" w:themeColor="accent1"/>"#;

fn styles() -> String {
    format!(
        r#"<w:docDefaults><w:rPrDefault><w:rPr>{DEFAULT_FONTS}{DEFAULT_COLOR}<w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults>
        <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>
        <w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:pPr><w:pBdr>{HEADING_BORDER}</w:pBdr>{HEADING_SHADING}</w:pPr><w:rPr>{HEADING_FONTS}<w:b/>{HEADING_COLOR}</w:rPr></w:style>
        <w:style w:type="character" w:styleId="Accent"><w:name w:val="Accent"/><w:rPr>{STYLE_COLOR}</w:rPr></w:style>
        <w:style w:type="table" w:styleId="Themed"><w:name w:val="Themed"/><w:tblPr><w:tblBorders>{TABLE_BORDER}</w:tblBorders></w:tblPr><w:tblStylePr w:type="firstRow"><w:rPr>{RUN_COLOR}</w:rPr><w:tcPr><w:tcBorders>{STYLE_HEADER_BORDER}</w:tcBorders>{STYLE_HEADER_FILL}</w:tcPr></w:tblStylePr></w:style>"#
    )
}

fn body() -> String {
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Heading</w:t></w:r></w:p>
        <w:p><w:pPr><w:pBdr>{HEADING_BORDER}</w:pBdr>{HEADING_SHADING}</w:pPr><w:r><w:rPr>{RUN_FONTS}{RUN_COLOR}{RUN_UNDERLINE}{RUN_BORDER}{RUN_SHADING}</w:rPr><w:t>Themed run</w:t></w:r></w:p>
        <w:tbl><w:tblPr><w:tblStyle w:val="Themed"/><w:tblW w:w="0" w:type="auto"/><w:tblBorders>{TABLE_BORDER}</w:tblBorders>{CELL_SHADING}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid>
        <w:tr><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/><w:tcBorders>{CELL_BORDER}</w:tcBorders>{CELL_SHADING}</w:tcPr><w:p><w:r><w:t>cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
        <w:p><w:r><w:rPr>{LOWER_COLOR}{BARE_UNDERLINE}</w:rPr><w:t>Lower-case run</w:t></w:r></w:p>
        <w:p><w:r><w:rPr><w:rStyle w:val="Accent"/></w:rPr><w:t>Styled run</w:t></w:r></w:p>
        <w:p/>"#
    )
}

fn docx() -> Vec<u8> {
    let root = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="theme/theme1.xml"/></Relationships>"#;
    let document = format!(r#"<w:document xmlns:w="{W}"><w:body>{}<w:sectPr/></w:body></w:document>"#, body());
    let styles = format!(r#"<w:styles xmlns:w="{W}">{}</w:styles>"#, styles());
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, xml) in [
        ("_rels/.rels", root.to_string()),
        ("word/document.xml", document),
        ("word/_rels/document.xml.rels", rels.to_string()),
        ("word/styles.xml", styles),
        ("word/theme/theme1.xml", THEME.to_string()),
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

type Attrs = BTreeMap<String, String>;

/// The attributes of each `<tag …>` in `xml`, in order.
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
            let name = text[..eq].trim().to_string();
            let value_end = eq + 2 + text[eq + 2..].find('"').unwrap();
            attrs.insert(name, text[eq + 2..value_end].to_string());
            text = &text[value_end + 1..];
        }
        out.push(attrs);
        rest = &rest[end..];
    }
    out
}

/// The one element `snippet` is, as attributes.
fn element(snippet: &str) -> (String, Attrs) {
    let tag = snippet[1..snippet.find(' ').unwrap()].to_string();
    let attrs = elements(snippet, &tag).remove(0);
    (tag, attrs)
}

/// The text from `start` to the first `end` after it.
fn region<'a>(xml: &'a str, start: &str, end: &str) -> &'a str {
    let from = xml.find(start).unwrap_or_else(|| panic!("{start} not in {xml}"));
    let to = from + xml[from..].find(end).unwrap();
    &xml[from..to]
}

/// Every element in `expected` is in `xml` with exactly its attributes.
fn assert_kept(xml: &str, expected: &[&str], what: &str) {
    for snippet in expected {
        let (tag, attrs) = element(snippet);
        let found = elements(xml, &tag);
        assert!(found.contains(&attrs), "{what}: {snippet} not kept; found {found:?}");
    }
}

fn check(out: &[u8]) {
    let styles = part(out, "word/styles.xml");
    let defaults = region(&styles, "<w:docDefaults", "</w:docDefaults>");
    assert_kept(defaults, &[DEFAULT_FONTS, DEFAULT_COLOR], "docDefaults");
    let heading = region(&styles, r#"w:styleId="Heading1""#, "</w:style>");
    assert_kept(heading, &[HEADING_FONTS, HEADING_COLOR, HEADING_BORDER, HEADING_SHADING], "Heading1");
    let table = region(&styles, r#"w:styleId="Themed""#, "</w:style>");
    assert_kept(table, &[TABLE_BORDER, RUN_COLOR, STYLE_HEADER_FILL, STYLE_HEADER_BORDER], "table style");
    let accent = region(&styles, r#"w:styleId="Accent""#, "</w:style>");
    assert_kept(accent, &[STYLE_COLOR], "character style");
    let document = part(out, "word/document.xml");
    assert_kept(&document, &[RUN_FONTS, RUN_COLOR, RUN_UNDERLINE, RUN_BORDER, RUN_SHADING], "run");
    assert_kept(&document, &[HEADING_BORDER, HEADING_SHADING], "paragraph");
    assert_kept(&document, &[TABLE_BORDER, CELL_BORDER, CELL_SHADING], "table and cell");
    let lower = region(&document, "</w:tbl>", "Lower-case run");
    assert_kept(lower, &[LOWER_COLOR, BARE_UNDERLINE], "lower-case run");
    assert!(!elements(lower, "w:u")[0].contains_key("w:color"), "no colour added to a bare theme underline: {lower}");
}

#[test]
fn theme_references_survive_two_saves() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    for _ in 0..2 {
        let out = craft_docx::write(&doc).unwrap();
        check(&out);
        doc = craft_docx::read(&out).unwrap();
    }
}

#[test]
fn layout_still_gets_the_resolved_values() {
    let doc = craft_docx::read(&docx()).unwrap();
    let heading = doc.styles.get("Heading1").unwrap();
    // accent1 (4F81BD) 25% darker, as Word draws it; the file's 365F91 is only written back.
    assert_eq!(heading.chr.color, Some(TextColor::Rgb(Rgb(0x37, 0x60, 0x92))));
    assert_eq!(heading.chr.font.as_deref(), Some("Cambria"));
    assert_eq!(doc.styles.default_chr.font.as_deref(), Some("Calibri"));
}

fn themed_run(doc: &mut craft_wordmodel::Document) -> &mut CharProps {
    let block = std::sync::Arc::make_mut(&mut doc.body[1]);
    let craft_wordmodel::Block::Para(p) = block else { panic!("a paragraph") };
    &mut p.runs[0].props
}

#[test]
fn an_edited_colour_or_font_drops_its_reference() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let run = themed_run(&mut doc);
    // Through overlay, as formatting commands apply a patch: the reference goes at once.
    run.overlay(&CharProps { color: Some(TextColor::Rgb(Rgb(0xFF, 0, 0))), ..CharProps::default() });
    assert!(run.theme.as_ref().is_some_and(|t| t.color.is_none() && t.font_ea.is_some()), "only the colour's reference goes");
    // Set directly: the reference no longer holds, so it isn't written.
    run.font_ea = Some("SimSun".into());
    run.underline_color = Some(Rgb(1, 2, 3));
    let out = craft_docx::write(&doc).unwrap();
    let document = part(&out, "word/document.xml");
    let rpr = region(&document, "<w:pBdr>", "Themed run");
    assert!(!rpr.contains("accent2"), "the edited colour is fixed: {rpr}");
    assert!(rpr.contains(r#"<w:color w:val="FF0000"/>"#), "{rpr}");
    assert!(!rpr.contains("w:eastAsiaTheme"), "the edited East Asian font is fixed: {rpr}");
    assert!(rpr.contains(r#"w:eastAsia="SimSun""#), "{rpr}");
    assert!(!rpr.contains("accent3"), "the edited underline colour is fixed: {rpr}");
    // What wasn't edited keeps its reference.
    assert_kept(rpr, &[RUN_BORDER, RUN_SHADING], "unedited run properties");
    // The styles are untouched.
    assert_kept(region(&part(&out, "word/styles.xml"), r#"w:styleId="Heading1""#, "</w:style>"), &[HEADING_COLOR, HEADING_FONTS], "Heading1");
}

#[test]
fn a_style_font_edit_drops_only_the_latin_slots() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let sheet = std::sync::Arc::make_mut(&mut doc.styles);
    let heading = sheet.styles.iter_mut().find(|s| s.id == "Heading1").unwrap();
    heading.chr.overlay(&CharProps { font: Some("Arial".into()), ..CharProps::default() });
    let out = craft_docx::write(&doc).unwrap();
    let styles = part(&out, "word/styles.xml");
    let heading = region(&styles, r#"w:styleId="Heading1""#, "</w:style>");
    let fonts = elements(heading, "w:rFonts").remove(0);
    assert_eq!(fonts.get("w:ascii").map(String::as_str), Some("Arial"));
    assert_eq!(fonts.get("w:hAnsi").map(String::as_str), Some("Arial"));
    assert!(!fonts.contains_key("w:asciiTheme") && !fonts.contains_key("w:hAnsiTheme"), "{fonts:?}");
    assert_eq!(fonts.get("w:eastAsiaTheme").map(String::as_str), Some("majorEastAsia"));
    assert_eq!(fonts.get("w:cstheme").map(String::as_str), Some("majorBidi"));
    assert_kept(heading, &[HEADING_COLOR], "Heading1 colour");
}

/// The `w:rPr` of the run whose text is `text`.
fn run_rpr<'a>(document: &'a str, text: &str) -> &'a str {
    let at = document.find(text).unwrap();
    let start = document[..at].rfind("<w:r>").unwrap();
    &document[start..at]
}

fn nth_run(doc: &mut craft_wordmodel::Document, block: usize) -> &mut CharProps {
    let block = std::sync::Arc::make_mut(&mut doc.body[block]);
    let craft_wordmodel::Block::Para(p) = block else { panic!("a paragraph") };
    &mut p.runs[0].props
}

#[test]
fn a_file_without_theme_references_is_written_as_before() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    // A document made in the app: no references anywhere.
    themed_run(&mut doc).theme = None;
    let out = craft_docx::write(&doc).unwrap();
    let document = part(&out, "word/document.xml");
    assert_eq!(
        run_rpr(&document, "Themed run"),
        concat!(
            r#"<w:r><w:rPr><w:color w:val="953735"/><w:u w:val="single" w:color="9BBB59"/>"#,
            r#"<w:bdr w:val="single" w:sz="4" w:space="0" w:color="4BACC6"/><w:shd w:val="clear" w:color="auto" w:fill="E6E0EC"/></w:rPr>"#,
            r#"<w:t xml:space="preserve">"#
        )
    );
}

#[test]
fn stale_references_change_nothing() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    let run = themed_run(&mut doc);
    let mut refs = run.theme.clone().unwrap();
    // The East Asian slot gave no value, so it holds while the run has none: leave it out.
    refs.font_ea = None;
    // The references with nothing they were for: none holds.
    let stale = CharProps { theme: Some(refs.clone()), ..CharProps::default() };
    assert!(stale.is_empty());
    assert_eq!(stale, CharProps::default());
    assert_eq!(stale.formatting().theme, None);
    assert!(!craft_docx_has_rpr(&stale));
    // Equal to the same formatting without them, so such runs coalesce and show one format.
    let red = CharProps { color: Some(TextColor::Rgb(Rgb(0xFF, 0, 0))), ..CharProps::default() };
    assert_eq!(CharProps { theme: Some(refs), ..red.clone() }, red);
    // Saved, the run gets no properties at all.
    *themed_run(&mut doc) = stale;
    let out = craft_docx::write(&doc).unwrap();
    assert_eq!(run_rpr(&part(&out, "word/document.xml"), "Themed run"), r#"<w:r><w:t xml:space="preserve">"#);
}

/// Whether `c` makes a `w:rPr`: what `write::props::has_rpr` checks.
fn craft_docx_has_rpr(c: &CharProps) -> bool {
    !c.formatting().is_empty()
}

#[test]
fn a_run_set_over_a_themed_style_gets_a_fixed_colour() {
    let mut doc = craft_docx::read(&docx()).unwrap();
    // The run's colour came from its character style's theme colour; set it on the run.
    let run = nth_run(&mut doc, 4);
    assert_eq!(run.style.as_deref(), Some("Accent"));
    run.overlay(&CharProps { color: Some(TextColor::Rgb(Rgb(0xFF, 0, 0))), ..CharProps::default() });
    let out = craft_docx::write(&doc).unwrap();
    assert_eq!(
        run_rpr(&part(&out, "word/document.xml"), "Styled run"),
        r#"<w:r><w:rPr><w:rStyle w:val="Accent"/><w:color w:val="FF0000"/></w:rPr><w:t xml:space="preserve">"#
    );
    assert_kept(region(&part(&out, "word/styles.xml"), r#"w:styleId="Accent""#, "</w:style>"), &[STYLE_COLOR], "the style");
}
