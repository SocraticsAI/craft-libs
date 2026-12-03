# Modifications by Socratics

Each `socratics-93dac78c-N` tag of the [SocraticsAI/craft-libs](https://github.com/SocraticsAI/craft-libs) fork is
craft-libs at commit `93dac78c` upstream ([storytold/craft-libs](https://github.com/storytold/craft-libs), Apache-2.0
OR MIT), plus the changes below. Socratics builds its document editor (WordCraft) on these tags. Every file the
changes touch carries a notice on its first line.

## Changes

1. **Theme fonts and colours written back** (2026). A DOCX that names theme fonts or colours (`w:asciiTheme`,
   `w:hAnsiTheme`, `w:eastAsiaTheme`, `w:cstheme`, `w:themeColor`/`w:themeTint`/`w:themeShade`,
   `w:themeFill`/`w:themeFillTint`/`w:themeFillShade`) keeps them on save: they were resolved to fixed fonts and
   colours when read, so every Word-authored file lost them (docDefaults and the built-in styles carry them) and
   `365F91` came back as `376092`.
   - Model: `craft_wordmodel::props::ThemeRefs` (with `ThemeColorRef`, `ThemeColorSlot`, `ThemeFont`,
     `LatinThemeFonts`, `ScriptThemeFont`, `BorderThemeRefs`) is kept in a new `theme` field on `CharProps`
     (fonts, colour, underline colour, shading, `w:bdr`), `ParaProps`, `TableProps` and `CellProps` (shading
     and borders), and per part in `TableStyleParts::theme` (cell shading and borders). Layout and drawing
     still use the resolved values and never read these.
   - Each reference holds the value the reader gave its property and, as the file's own text, the fixed value
     written beside it (`w:val`, `w:color`, `w:fill`, `w:ascii`/`w:hAnsi`) and the tint and shade (`bf` stays
     `bf`). A reference holds while its property still has the value read; `CharProps::live_theme` (and
     `ParaProps`', `TableProps`', `CellProps`') gives the ones that do, and only those are written, so an edit
     that sets the font or colour drops it. Nothing is added that the file didn't have (a `w:u` or `w:color`
     with a theme colour and no fixed one is written without one; shading and borders always get a fill and a
     colour, as before). `CharProps::overlay` and `ParaProps::overlay` drop a reference at once when a patch
     sets its value without one of its own, and carry a patch's reference for a value it doesn't set only when
     it gave none (an East Asian or complex-script theme font left to inherit); `CharProps::minus` drops the
     references the base has too. `PartialEq` on the four property structs compares the references that hold,
     not stale ones, so a stale reference doesn't stop runs coalescing, show mixed formatting, or make
     properties non-empty (no empty `w:rPr`); `CharProps::formatting` leaves stale ones out.
   - Read in `docx/src/read/props.rs` (`rpr`, `ppr`, `tblpr`, `tcpr`, the new `PropCtx::border_refs` and
     `theme_ref`) and `docx/src/read/styles.rs` (table style parts); written in `docx/src/write/props.rs`
     (`rpr_inner`'s `w:rFonts`, `w:color`, `w:u`, `w:bdr`, `w:shd`; `borders` takes the references) and
     `docx/src/write/styles.rs`. Page borders and a shading pattern's own `w:themeColor` are not kept.
   - Files: `crates/wordmodel/src/{props.rs,styles.rs,props/char_props.rs,props/para_props.rs,props/table_props.rs,props/theme_refs.rs}`,
     `crates/docx/src/{read.rs,read/props.rs,read/styles.rs,write/props.rs,write/styles.rs,write/story/section.rs}`,
     `crates/docx/tests/it/{main.rs,roundtrip.rs,theme_refs.rs}`. Could be proposed upstream.
2. **Partial cell margins written back** (2026). A `w:tblCellMar` that leaves sides out was written back with every
   missing side as 0: in a table style (Google Docs gives each table's style an empty one, based on a style with
   100-twip margins) it took the inherited margins away, in Word and in layout. Now:
   - Table styles: a `w:tblCellMar` with every side is `TableStyleParts::cell_margins` as before; one that leaves
     sides out (or is empty) is the new `TableStyleParts::cell_margin_sides`, written back with only its sides.
     `TableStyleParts::overlay` lays its sides over the based-on style's margins, and `StyleSheet::table_style`
     fills the sides no style in the chain gives as the reader does a table's: Word's (`styles::WORD_CELL_MARGINS`,
     which `craft_docx`'s reader now re-exports), or none in a file without a default table style (the new
     `StyleSheet::no_default_table_style`). Layout gets the inherited sides; an empty one changes nothing.
   - Tables and rows: the reader already filled a partial `w:tblCellMar`'s missing sides from the style
     (`TableProps::cell_margins`, which layout uses); a row's `w:tblPrEx` one now fills them from the table's
     margins instead of 0. The sides given are kept in the new `TableProps::partial_cell_margins`
     (`PartialCellMargins`, with the table style they inherited from) and written back alone while the margins
     and that style are unchanged, a tracked change's old properties included. Restyled or edited, the margins
     the app shows are written whole. `TableProps` equality compares only the partial sides that would still be
     written, and `CellProps` equality only `partial_margins` that `margins` doesn't override.
   - Cells already kept a partial `w:tcMar` (`CellProps::partial_margins`).
   - Files: `crates/wordmodel/src/{props.rs,styles.rs,props/table_props.rs}`,
     `crates/docx/src/{read/props.rs,read/styles.rs,read/story/blocks.rs,write/props.rs,write/styles.rs,write/story/blocks.rs}`,
     `crates/docx/tests/it/{main.rs,partial_cell_margins.rs}`. Could be proposed upstream.
3. **A table style's own cell formatting and its conditional formats' table properties** (2026). A table style's
   `w:tcPr` (beside its `w:tblPr`: every cell's `w:vAlign`, `w:tcBorders`, `w:tcMar`, `w:shd`…, as in Word's
   built-in Medium Grid and Medium Shading styles) was dropped, and so was a conditional format's
   `w:tblStylePr/w:tblPr/w:tblCellMar`.
   - Model: `TableStyleParts::cell` (the style's `w:tcPr` read as `CellProps`, theme fills and partial margins
     included) and `TableStyleParts::part_cell_margins` (each conditional format's `w:tblCellMar`, the sides as
     read). `TableStyleParts::overlay` carries them down the based-on chain, and `StyleSheet::table_style` gives
     layout the style's own shading (as the whole table's fill when no conditional format sets one) and vertical
     alignment (the whole table's, unless its conditional format sets one).
   - Written back in schema order: the style's `w:tcPr` after its `w:tblPr` (`props::style_tcpr`, a cell's
     formatting without its width, span and merge), a conditional format's `w:tblPr` after its `w:rPr`. A file
     without them is written as before.
   - Files: `crates/wordmodel/src/styles.rs`, `crates/docx/src/{read/styles.rs,write/props.rs,write/styles.rs}`,
     `crates/docx/tests/it/{main.rs,table_style_cells.rs}`. Could be proposed upstream.
4. **Shading turned off** (2026). A `w:shd` that turns shading off (`w:val="nil"`, or `w:val="clear"` over an
   automatic fill: `w:color="auto" w:fill="auto"`) overrides shading a style gives, but was read as no shading at
   all and dropped, so the style's shading came back, in Word and in layout. A pattern over an automatic fill
   (`w:val="pct20"`) isn't one (Word draws it) and is read as before; attributes in unknown namespaces aren't kept
   (they can't be written back).
   - Model: `props::ShadingOff` (the element's attributes as read) in a new `shading_off` on `CharProps`,
     `ParaProps` and `CellProps` (boxed, so the properties stay small), and `TableStyleParts::part_shading_off`
     for conditional formats. A table style's own `w:tcPr` (`TableStyleParts::cell`) has it through `CellProps`.
   - Layout: `CharProps::overlay` and `ParaProps::overlay` (and so `StyleSheet::resolve_char`/`resolve_para`)
     clear the shading under an off-switch, and one setting shading drops the off-switch under it;
     `TableStyleParts::overlay` does the same for a table style's own cell and, per conditional format, clears the
     fill under an off-switch and keeps it off unless a style over it shades that part; `StyleSheet::table_style`
     doesn't make the style's own cell shading the table's fill when the whole table's format turns it off. A cell's `live_shading_off()` says its fill is
     off whatever its table style gives (for an app's layout to honour), and `part_shading_off` says the same for
     a conditional format. Equality compares the off-switch only where no shading is set over it.
   - Written back as read wherever it was: run and paragraph properties, styles' run and paragraph properties,
     cells, a table style's own cell and its conditional formats.
   - Files: `crates/wordmodel/src/{props.rs,styles.rs,props/color.rs,props/char_props.rs,props/para_props.rs,props/table_props.rs}`,
     `crates/docx/src/{read/props.rs,read/styles.rs,write/props.rs,write/styles.rs}`,
     `crates/docx/tests/it/{main.rs,roundtrip.rs,shading_off.rs}`. Could be proposed upstream.
