// Added by Socratics, 2026. See MODIFICATIONS.md.
//! Theme references a reader kept beside the fonts and colours it resolved them to, so a writer
//! can write them back: a style or run that says "the theme's body font" or "accent 1, 25%
//! darker" still says so after a save, and follows the theme when it changes.
//!
//! Layout and drawing use the resolved values ([`CharProps::font`](super::CharProps::font),
//! [`CharProps::color`](super::CharProps::color)…) and never these. Each reference remembers the
//! value the reader gave its property and is written back only while the property still has it,
//! so an edit that sets the font or colour drops the reference with it; setting a value through
//! `overlay` drops it at once.

use super::color::{Rgb, TextColor};
use super::para_props::{Border, Borders};
use super::{Deserialize, Serialize};

/// A theme font slot (`ST_Theme`, ECMA-376 §17.18.96): `w:asciiTheme`, `w:hAnsiTheme`,
/// `w:eastAsiaTheme`, `w:cstheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeFont {
    MajorEastAsia,
    MajorBidi,
    MajorAscii,
    MajorHAnsi,
    MinorEastAsia,
    MinorBidi,
    MinorAscii,
    MinorHAnsi,
}

impl ThemeFont {
    pub fn from_ooxml(s: &str) -> Option<ThemeFont> {
        Some(match s {
            "majorEastAsia" => ThemeFont::MajorEastAsia,
            "majorBidi" => ThemeFont::MajorBidi,
            "majorAscii" => ThemeFont::MajorAscii,
            "majorHAnsi" => ThemeFont::MajorHAnsi,
            "minorEastAsia" => ThemeFont::MinorEastAsia,
            "minorBidi" => ThemeFont::MinorBidi,
            "minorAscii" => ThemeFont::MinorAscii,
            "minorHAnsi" => ThemeFont::MinorHAnsi,
            _ => return None,
        })
    }
    pub fn ooxml(self) -> &'static str {
        match self {
            ThemeFont::MajorEastAsia => "majorEastAsia",
            ThemeFont::MajorBidi => "majorBidi",
            ThemeFont::MajorAscii => "majorAscii",
            ThemeFont::MajorHAnsi => "majorHAnsi",
            ThemeFont::MinorEastAsia => "minorEastAsia",
            ThemeFont::MinorBidi => "minorBidi",
            ThemeFont::MinorAscii => "minorAscii",
            ThemeFont::MinorHAnsi => "minorHAnsi",
        }
    }
}

/// A theme colour slot (`ST_ThemeColor`, ECMA-376 §17.18.97).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeColorSlot {
    Dark1,
    Light1,
    Dark2,
    Light2,
    Accent1,
    Accent2,
    Accent3,
    Accent4,
    Accent5,
    Accent6,
    Hyperlink,
    FollowedHyperlink,
    None,
    Background1,
    Text1,
    Background2,
    Text2,
}

impl ThemeColorSlot {
    pub fn from_ooxml(s: &str) -> Option<ThemeColorSlot> {
        Some(match s {
            "dark1" => ThemeColorSlot::Dark1,
            "light1" => ThemeColorSlot::Light1,
            "dark2" => ThemeColorSlot::Dark2,
            "light2" => ThemeColorSlot::Light2,
            "accent1" => ThemeColorSlot::Accent1,
            "accent2" => ThemeColorSlot::Accent2,
            "accent3" => ThemeColorSlot::Accent3,
            "accent4" => ThemeColorSlot::Accent4,
            "accent5" => ThemeColorSlot::Accent5,
            "accent6" => ThemeColorSlot::Accent6,
            "hyperlink" => ThemeColorSlot::Hyperlink,
            "followedHyperlink" => ThemeColorSlot::FollowedHyperlink,
            "none" => ThemeColorSlot::None,
            "background1" => ThemeColorSlot::Background1,
            "text1" => ThemeColorSlot::Text1,
            "background2" => ThemeColorSlot::Background2,
            "text2" => ThemeColorSlot::Text2,
            _ => return None,
        })
    }
    pub fn ooxml(self) -> &'static str {
        match self {
            ThemeColorSlot::Dark1 => "dark1",
            ThemeColorSlot::Light1 => "light1",
            ThemeColorSlot::Dark2 => "dark2",
            ThemeColorSlot::Light2 => "light2",
            ThemeColorSlot::Accent1 => "accent1",
            ThemeColorSlot::Accent2 => "accent2",
            ThemeColorSlot::Accent3 => "accent3",
            ThemeColorSlot::Accent4 => "accent4",
            ThemeColorSlot::Accent5 => "accent5",
            ThemeColorSlot::Accent6 => "accent6",
            ThemeColorSlot::Hyperlink => "hyperlink",
            ThemeColorSlot::FollowedHyperlink => "followedHyperlink",
            ThemeColorSlot::None => "none",
            ThemeColorSlot::Background1 => "background1",
            ThemeColorSlot::Text1 => "text1",
            ThemeColorSlot::Background2 => "background2",
            ThemeColorSlot::Text2 => "text2",
        }
    }
}

/// A theme colour as a file gave it: `w:themeColor` (or `w:themeFill`) with its tint and shade,
/// and the fixed colour written beside it (`w:val`, `w:color`, `w:fill`). The tint, shade and
/// fixed colour are the file's own text (`bf`, `365f91`), written back as they were.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColorRef {
    pub slot: ThemeColorSlot,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shade: Option<String>,
    /// The fixed colour beside it, as read (`365F91`, `auto`); `None` = none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<String>,
    /// The colour the reader gave the property. The reference holds while the property still
    /// has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<TextColor>,
}

impl ThemeColorRef {
    /// Whether the reference still holds for a property whose colour is now `current`.
    pub fn holds(&self, current: Option<TextColor>) -> bool {
        self.read == current
    }
    /// [`ThemeColorRef::holds`] for a property that is a plain colour (shading, borders).
    pub fn holds_rgb(&self, current: Option<Rgb>) -> bool {
        self.holds(current.map(TextColor::Rgb))
    }
}

/// `w:asciiTheme` / `w:hAnsiTheme` as read, with the fixed `w:ascii` / `w:hAnsi` beside them and
/// the font the reader gave the run ([`CharProps::font`](super::CharProps::font)).
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LatinThemeFonts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascii_theme: Option<ThemeFont>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h_ansi_theme: Option<ThemeFont>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascii: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h_ansi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<String>,
}

impl LatinThemeFonts {
    /// Whether the reference still holds for a run whose font is now `font`.
    pub fn holds(&self, font: Option<&str>) -> bool {
        self.read.as_deref() == font
    }
}

/// `w:eastAsiaTheme` or `w:cstheme` as read, with the font the reader gave the run
/// ([`CharProps::font_ea`](super::CharProps::font_ea) /
/// [`CharProps::font_cs`](super::CharProps::font_cs); usually none, as the slot inherits).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptThemeFont {
    pub theme: ThemeFont,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<String>,
}

impl ScriptThemeFont {
    /// Whether the reference still holds for a run whose font for the script is now `font`.
    pub fn holds(&self, font: Option<&str>) -> bool {
        self.read.as_deref() == font
    }
}

/// The theme references of the borders on each side ([`Borders`](super::Borders)'s sides).
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BorderThemeRefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<ThemeColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<ThemeColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<ThemeColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<ThemeColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub between: Option<ThemeColorRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inside_v: Option<ThemeColorRef>,
}

impl BorderThemeRefs {
    pub fn is_empty(&self) -> bool {
        *self == BorderThemeRefs::default()
    }
}

/// The theme references of one set of properties (a run's, a paragraph's, a table's or a
/// cell's); each field is only used where the properties have that value.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ThemeRefs {
    /// `w:rFonts` Latin slots ([`CharProps::font`](super::CharProps::font)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<LatinThemeFonts>,
    /// `w:eastAsiaTheme` ([`CharProps::font_ea`](super::CharProps::font_ea)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_ea: Option<ScriptThemeFont>,
    /// `w:cstheme` ([`CharProps::font_cs`](super::CharProps::font_cs)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_cs: Option<ScriptThemeFont>,
    /// `w:color` ([`CharProps::color`](super::CharProps::color)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<ThemeColorRef>,
    /// `w:u/@w:themeColor` ([`CharProps::underline_color`](super::CharProps::underline_color)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<ThemeColorRef>,
    /// `w:shd/@w:themeFill`: the shading of a run, paragraph, table or cell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shading: Option<ThemeColorRef>,
    /// `w:bdr` ([`CharProps::border`](super::CharProps::border)).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<ThemeColorRef>,
    /// `w:pBdr`, `w:tblBorders`, `w:tcBorders`.
    #[serde(skip_serializing_if = "BorderThemeRefs::is_empty")]
    pub borders: BorderThemeRefs,
}

impl ThemeRefs {
    pub fn is_empty(&self) -> bool {
        *self == ThemeRefs::default()
    }
    /// `Some` unless empty, boxed for a properties struct.
    pub fn boxed(self) -> Option<Box<ThemeRefs>> {
        (!self.is_empty()).then(|| Box::new(self))
    }
}

impl BorderThemeRefs {
    /// The references that still hold for `borders`.
    pub fn live(&self, borders: Option<&Borders>) -> BorderThemeRefs {
        let Some(b) = borders else { return BorderThemeRefs::default() };
        let side = |r: &Option<ThemeColorRef>, x: Option<Border>| r.clone().filter(|r| x.is_some_and(|x| r.holds_rgb(x.color)));
        BorderThemeRefs {
            top: side(&self.top, b.top),
            left: side(&self.left, b.left),
            bottom: side(&self.bottom, b.bottom),
            right: side(&self.right, b.right),
            between: side(&self.between, b.between),
            inside_v: side(&self.inside_v, b.inside_v),
        }
    }
}

/// The references of a paragraph, table or cell (`theme`) that still hold for its `shading` and
/// `borders`; `None` when none does.
pub(crate) fn live_box_theme(theme: Option<&ThemeRefs>, shading: Option<Rgb>, borders: Option<&Borders>) -> Option<ThemeRefs> {
    let t = theme?;
    let live = ThemeRefs {
        shading: t.shading.clone().filter(|r| shading.is_some() && r.holds_rgb(shading)),
        borders: t.borders.live(borders),
        ..ThemeRefs::default()
    };
    (!live.is_empty()).then_some(live)
}

/// Which values a patch sets, for [`overlay_theme`].
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PatchSets {
    pub font: bool,
    pub font_ea: bool,
    pub font_cs: bool,
    pub color: bool,
    pub underline: bool,
    pub shading: bool,
    pub border: bool,
    pub borders: bool,
}

impl PatchSets {
    pub fn any(&self) -> bool {
        let PatchSets { font, font_ea, font_cs, color, underline, shading, border, borders } = *self;
        font || font_ea || font_cs || color || underline || shading || border || borders
    }
}

/// `theme` with `patch`'s applied for each value `patch` sets (`set`): a patch that sets a value
/// replaces the reference to it with its own, or with none. A patch reference for a value it
/// doesn't set comes along only when it gave no value (an East Asian or complex-script theme font
/// left to inherit).
pub(crate) fn overlay_theme(theme: &mut Option<Box<ThemeRefs>>, patch: Option<&ThemeRefs>, set: PatchSets) {
    let mut t = theme.take().map(|b| *b).unwrap_or_default();
    let p = patch.cloned().unwrap_or_default();
    if set.font || p.font.as_ref().is_some_and(|r| r.read.is_none()) {
        t.font = p.font;
    }
    if set.font_ea || p.font_ea.as_ref().is_some_and(|r| r.read.is_none()) {
        t.font_ea = p.font_ea;
    }
    if set.font_cs || p.font_cs.as_ref().is_some_and(|r| r.read.is_none()) {
        t.font_cs = p.font_cs;
    }
    if set.color || p.color.as_ref().is_some_and(|r| r.read.is_none()) {
        t.color = p.color;
    }
    if set.underline {
        t.underline = p.underline;
    }
    if set.shading {
        t.shading = p.shading;
    }
    if set.border {
        t.border = p.border;
    }
    if set.borders {
        t.borders = p.borders;
    }
    *theme = t.boxed();
}

/// `theme` without the references `base` has too (see `CharProps::minus`).
pub(crate) fn minus_theme(theme: &mut Option<Box<ThemeRefs>>, base: Option<&ThemeRefs>) {
    let Some(b) = base else { return };
    let Some(mut t) = theme.take().map(|b| *b) else { return };
    macro_rules! drop_same {
        ($($f:ident),*) => {
            $( if t.$f == b.$f { t.$f = Default::default(); } )*
        };
    }
    drop_same!(font, font_ea, font_cs, color, underline, shading, border, borders);
    *theme = t.boxed();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accent(read: Rgb) -> ThemeColorRef {
        ThemeColorRef {
            slot: ThemeColorSlot::Accent1,
            tint: None,
            shade: Some("BF".into()),
            fixed: Some(read.hex()),
            read: Some(TextColor::Rgb(read)),
        }
    }

    #[test]
    fn slot_names_round_trip() {
        for s in [
            "dark1",
            "light1",
            "dark2",
            "light2",
            "accent1",
            "accent6",
            "hyperlink",
            "followedHyperlink",
            "none",
            "background1",
            "text1",
            "background2",
            "text2",
        ] {
            assert_eq!(ThemeColorSlot::from_ooxml(s).map(ThemeColorSlot::ooxml), Some(s));
        }
        for s in ["majorEastAsia", "majorBidi", "majorAscii", "majorHAnsi", "minorEastAsia", "minorBidi", "minorAscii", "minorHAnsi"] {
            assert_eq!(ThemeFont::from_ooxml(s).map(ThemeFont::ooxml), Some(s));
        }
        assert_eq!(ThemeColorSlot::from_ooxml("accent7"), None);
        assert_eq!(ThemeFont::from_ooxml("minor"), None);
    }

    #[test]
    fn a_reference_holds_while_its_value_does() {
        let r = accent(Rgb(0x36, 0x5F, 0x91));
        assert!(r.holds_rgb(Some(Rgb(0x36, 0x5F, 0x91))));
        assert!(!r.holds_rgb(Some(Rgb(0xFF, 0, 0))));
        assert!(!r.holds(None));
    }

    #[test]
    fn a_patch_setting_the_value_replaces_the_reference() {
        let mut theme = ThemeRefs { color: Some(accent(Rgb(1, 2, 3))), ..Default::default() }.boxed();
        overlay_theme(&mut theme, None, PatchSets { color: true, ..PatchSets::default() });
        assert_eq!(theme, None, "a colour set without a reference drops the old one");

        let mut theme = ThemeRefs { color: Some(accent(Rgb(1, 2, 3))), ..Default::default() }.boxed();
        overlay_theme(&mut theme, None, PatchSets { font: true, ..PatchSets::default() });
        assert!(theme.is_some_and(|t| t.color.is_some()), "setting another value keeps it");

        let ea = ScriptThemeFont { theme: ThemeFont::MinorEastAsia, read: None };
        let patch = ThemeRefs { font_ea: Some(ea.clone()), ..Default::default() };
        let mut theme = None;
        overlay_theme(&mut theme, Some(&patch), PatchSets::default());
        assert_eq!(theme.and_then(|t| t.font_ea), Some(ea), "a reference without its value comes along");

        // A patch's reference for a value it doesn't set (a stale one) doesn't come along.
        let patch = ThemeRefs { color: Some(accent(Rgb(1, 2, 3))), ..Default::default() };
        let mut theme = None;
        overlay_theme(&mut theme, Some(&patch), PatchSets { font: true, ..PatchSets::default() });
        assert_eq!(theme, None);
    }

    #[test]
    fn minus_drops_the_references_the_base_has() {
        let shared = accent(Rgb(1, 2, 3));
        let mut theme = ThemeRefs { color: Some(shared.clone()), underline: Some(accent(Rgb(4, 5, 6))), ..Default::default() }.boxed();
        let base = ThemeRefs { color: Some(shared), ..Default::default() };
        minus_theme(&mut theme, Some(&base));
        let t = theme.expect("the underline reference stays");
        assert_eq!(t.color, None);
        assert!(t.underline.is_some());
    }
}
