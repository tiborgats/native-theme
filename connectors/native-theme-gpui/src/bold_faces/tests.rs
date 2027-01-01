//! A variable font of one letter, made here, written out at a weight and
//! drawn by official GPUI's own text system for Linux.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

use gpui::{FontRun, FontWeight, Pixels, PlatformTextSystem, TestAppContext, px};
use native_theme::fonts::{SystemFace, system_face};
use native_theme::{FontStyle, Preset, Theme, ThemeContext};
use ttf_parser::{Face, GlyphId, Tag};

use super::instance::{file, instance};
use super::{BOLD, REGULAR, has_bold, provide_from, weights_of, written};

/// The made font's family, which no system has.
const FAMILY: &str = "Native Theme Trial";
/// Its letter, `m`: a box from 100 to 300, 400 wide with its bearings, in a
/// font of 1000 units; at the weight 900, the end of its axis, 250 wider.
const LETTER: GlyphId = GlyphId(1);
/// By how much the box is wider at [`BOLD`], three fifths of the way.
const WIDER: u16 = 150;

/// Big-endian numbers after each other.
fn words(numbers: &[i16]) -> Vec<u8> {
    numbers.iter().flat_map(|n| n.to_be_bytes()).collect()
}

/// A table of `length` zeros but for the numbers at the places given.
fn table(length: usize, numbers: &[(usize, i16)]) -> Vec<u8> {
    let mut table = vec![0; length];
    for (place, number) in numbers {
        table
            .get_mut(*place..*place + 2)
            .unwrap()
            .copy_from_slice(&number.to_be_bytes());
    }
    table
}

/// The names fontdb asks of a font: family, style, full and PostScript name.
fn names(family: &str) -> Vec<u8> {
    let names = [(1, family), (2, "Regular"), (4, family), (6, "NTTrial")];
    let count = names.len() as i16;
    let mut table = words(&[0, count, 6 + 12 * count]);
    let mut strings = Vec::new();
    for (id, name) in names {
        let utf16: Vec<u8> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
        // Windows, Unicode, English (United States).
        table.extend(words(&[3, 1, 0x409, id]));
        table.extend(words(&[utf16.len() as i16, strings.len() as i16]));
        strings.extend(utf16);
    }
    table.extend(strings);
    table
}

/// The change of the box by weight (`gvar`): its right side, points 1 and 2,
/// and the advance, the second of the four points after the outline's.
fn changes() -> Vec<u8> {
    let mut glyph = words(&[1, 10, 19]);
    // A peak of its own, at the end of the axis, and all points.
    glyph.extend(0xA000_u16.to_be_bytes());
    glyph.extend(0x4000_u16.to_be_bytes());
    glyph.push(0);
    // Eight steps of x in two bytes each, then eight of y that are 0.
    glyph.push(0x47);
    glyph.extend(words(&[0, 250, 250, 0, 0, 250, 0, 0]));
    glyph.push(0x87);
    glyph.push(0);
    let mut table = words(&[1, 0, 1, 0, 0, 26, 2, 0, 0, 26]);
    table.extend(words(&[0, 0, glyph.len() as i16 / 2]));
    table.extend(glyph);
    table
}

/// The variable font's tables, its weight axis from 400 to 900.
fn tables() -> BTreeMap<Tag, Cow<'static, [u8]>> {
    tables_of(FAMILY)
}

/// The same font's under the name `family`.
fn tables_of(family: &str) -> BTreeMap<Tag, Cow<'static, [u8]>> {
    let head = table(
        54,
        &[
            (0, 1),
            (12, 0x5F0F),
            (14, 0x3CF5),
            (18, 1000),
            (36, 100),
            (40, 300),
            (42, 700),
            (50, 1),
        ],
    );
    let maxp = table(32, &[(0, 1), (4, 2), (6, 4), (8, 1), (14, 1)]);
    let post = table(32, &[(0, 3)]);
    let mut fvar = words(&[1, 0, 16, 2, 1, 20, 0, 8]);
    fvar.extend(b"wght");
    fvar.extend(words(&[400, 0, 400, 0, 900, 0, 0, 2]));
    // `m` alone, as a group of the 32-bit subtable.
    let mut cmap = words(&[0, 1, 3, 10, 0, 12, 12, 0]);
    for number in [28, 0, 1, u32::from('m'), u32::from('m'), 1] {
        cmap.extend(number.to_be_bytes());
    }
    let mut glyf = words(&[1, 100, 0, 300, 700, 3, 0]);
    glyf.extend([1; 4]);
    glyf.extend(words(&[100, 200, 0, -200, 0, 0, 700, 0]));
    glyf.resize(36, 0);
    [
        (b"head", head),
        (
            b"hhea",
            table(36, &[(0, 1), (4, 800), (6, -200), (10, 400), (34, 2)]),
        ),
        (b"hmtx", words(&[400, 0, 400, 100])),
        (b"maxp", maxp),
        (
            b"OS/2",
            table(96, &[(0, 4), (4, 400), (6, 5), (62, 0b0100_0000)]),
        ),
        (b"name", names(family)),
        (b"post", post),
        (b"cmap", cmap),
        (b"glyf", glyf),
        (b"loca", words(&[0, 0, 0, 0, 0, 36])),
        (b"fvar", fvar),
        (b"gvar", changes()),
    ]
    .map(|(tag, table)| (Tag::from_bytes(tag), Cow::Owned(table)))
    .into()
}

/// The variable font as the system would give it.
fn variable() -> SystemFace {
    SystemFace {
        data: file(&tables()).unwrap().into(),
        index: 0,
        family: FAMILY.into(),
        weight: REGULAR,
        style: FontStyle::Normal,
    }
}

/// The made font at the weight 700 is a font without an axis that says 700
/// and has the box and the advance of that weight: without the variation
/// applied, both would be the regular letter's, 400 and up to 300.
#[test]
fn a_weight_is_written_as_a_font_of_its_own() {
    let source = variable();
    let regular = Face::parse(&source.data, 0).unwrap();
    assert!(regular.is_variable(), "precondition");
    assert_eq!(regular.glyph_hor_advance(LETTER), Some(400), "precondition");

    let data = instance(&source.data, 0, BOLD).unwrap();
    let bold = Face::parse(&data, 0).unwrap();
    assert!(!bold.is_variable());
    assert!(bold.is_bold());
    assert_eq!(bold.weight().to_number(), BOLD);
    assert_eq!(bold.number_of_glyphs(), 2);
    assert_eq!(bold.glyph_index('m'), Some(LETTER));
    assert_eq!(bold.glyph_hor_advance(LETTER), Some(400 + WIDER));
    let drawn = bold.glyph_bounding_box(LETTER).unwrap();
    assert_eq!((drawn.x_min, drawn.y_min), (100, 0));
    assert_eq!((drawn.x_max, drawn.y_max), (300 + 150, 700));
    // The glyph without an outline keeps its advance.
    assert_eq!(bold.glyph_bounding_box(GlyphId(0)), None);
    assert_eq!(bold.glyph_hor_advance(GlyphId(0)), Some(400));
}

/// No font comes of a weight the axis does not reach, of a font without
/// one, or of a file that is damaged; a letter drawn at the wrong weight
/// under the right name could not be told from a bold one.
#[test]
fn what_has_no_such_weight_gives_none() {
    let source = variable().data;
    for weight in [300, 950] {
        assert_eq!(instance(&source, 0, weight), None, "{weight}");
    }
    let of_its_own = instance(&source, 0, BOLD).unwrap();
    assert_eq!(instance(&of_its_own, 0, BOLD), None, "no axis");
    assert_eq!(instance(&source, 1, BOLD), None, "no such face");
    assert_eq!(instance(b"", 0, BOLD), None, "no font");

    for tag in [b"gvar", b"head", b"hhea", b"hmtx", b"maxp", b"OS/2"] {
        let mut without = tables();
        without.remove(&Tag::from_bytes(tag));
        // A font file without `head` is none `file` writes.
        let data = file(&without).unwrap_or_default();
        assert_eq!(instance(&data, 0, BOLD), None, "without {tag:?}");
    }
    let mut cut = tables();
    let gvar = cut.get_mut(&Tag::from_bytes(b"gvar")).unwrap();
    gvar.to_mut().truncate(40);
    assert_eq!(instance(&file(&cut).unwrap(), 0, BOLD), None, "cut gvar");
}

/// Official GPUI's text system for this desktop, with the system's fonts.
fn engine() -> Arc<dyn PlatformTextSystem> {
    gpui::platform::current_platform(true).text_system()
}

/// The letter `m` in the made family at 100 px, as gpui has it at a weight.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Letter {
    /// How wide a line of it alone is laid out.
    laid: Pixels,
    /// How many pixels wide it is drawn, in the face the line has it in.
    drawn: i32,
}

/// Whether `letter` is there and its line as wide as `units` of the font's
/// 1000.
fn is_laid(letter: Option<Letter>, units: u16) -> bool {
    letter.is_some_and(|letter| (f32::from(letter.laid) - f32::from(units) / 10.).abs() < 0.01)
}

/// `m` as `engine` lays it out and draws it at `weight`. The line is the way
/// of every text: cosmic-text looks for the face again there, by the family
/// and the weight of the one `font_id` gives, and the variable file answers
/// to every weight of its axis.
fn letter(engine: &dyn PlatformTextSystem, weight: u16) -> Option<Letter> {
    let asked = gpui::Font {
        weight: FontWeight(f32::from(weight)),
        ..gpui::font(FAMILY)
    };
    let font_id = engine.font_id(&asked).ok()?;
    let font_size = px(100.);
    #[allow(
        clippy::disallowed_methods,
        reason = "the text holds no newline and its one run is the whole text, so it neither \
                  splits a character nor runs past the text, the cases the ban names"
    )]
    let line = engine.layout_line("m", font_size, &[FontRun { len: 1, font_id }]);
    let laid_in = line.runs.first()?.font_id;
    assert_eq!(laid_in, font_id, "{weight}: laid out in the face asked for");
    let drawn = engine.glyph_raster_bounds(&gpui::RenderGlyphParams {
        font_id: laid_in,
        glyph_id: engine.glyph_for_char(laid_in, 'm')?,
        font_size,
        subpixel_variant: gpui::point(0, 0),
        scale_factor: 1.,
        is_emoji: false,
        subpixel_rendering: false,
        dilation: 0,
    });
    Some(Letter {
        laid: line.width,
        drawn: drawn.ok()?.size.width.0,
    })
}

/// The trial the module rests on: official GPUI lays out and draws the bold
/// letter of a family it has as a variable font alone at the regular
/// weight, and at the bold one after `provide_from`.
#[gpui::test]
fn gpui_draws_the_weight_written_out(base: &mut TestAppContext) {
    let engine = engine();
    let source = variable();
    engine
        .add_fonts(vec![Cow::Owned(source.data.to_vec())])
        .unwrap();
    let regular = letter(&*engine, REGULAR);
    assert!(is_laid(regular, 400), "{regular:?}");
    assert_eq!(letter(&*engine, BOLD), regular, "without the module");

    let app = TestAppContext::build_with_text_system(base.dispatcher.clone(), None, engine.clone());
    app.update(|cx| {
        provide_from(&FAMILY.into(), &BTreeSet::from([BOLD]), cx, |_| {
            Some(source.clone())
        });
    });
    assert_eq!(letter(&*engine, REGULAR), regular);
    let bold = letter(&*engine, BOLD);
    assert!(is_laid(bold, 400 + WIDER), "{bold:?}");
    // 15 px at 100 px, each side of the box on a pixel's edge or beside it.
    let wider = bold
        .zip(regular)
        .map(|(bold, regular)| bold.drawn - regular.drawn);
    assert!(matches!(wider, Some(14..=16)), "{wider:?} px wider");
}

/// The family is read from the disk once for each new weight: a theme
/// applied again, as at every change of the scheme, asks for nothing.
#[gpui::test]
fn a_weight_is_asked_for_once(base: &mut TestAppContext) {
    let engine = engine();
    let source = variable();
    engine
        .add_fonts(vec![Cow::Owned(source.data.to_vec())])
        .unwrap();
    let app = TestAppContext::build_with_text_system(base.dispatcher.clone(), None, engine);
    let asked = RefCell::new(Vec::new());
    for weights in [vec![BOLD], vec![BOLD], vec![BOLD, 800], vec![800]] {
        let weights: BTreeSet<u16> = weights.into_iter().collect();
        app.update(|cx| {
            provide_from(&FAMILY.into(), &weights, cx, |weight| {
                asked.borrow_mut().push(weight);
                Some(source.clone())
            });
        });
    }
    assert_eq!(asked.into_inner(), [REGULAR, BOLD, REGULAR, 800]);
}

/// The weights `provide_from` asks the system for and how gpui then draws
/// bold letters, where the made variable font is the one it has and
/// `system` gives the system's faces.
fn after(
    base: &TestAppContext,
    family: &'static str,
    system: impl Fn(u16) -> Option<SystemFace>,
) -> (Vec<u16>, Option<Letter>) {
    let engine = engine();
    engine
        .add_fonts(vec![Cow::Owned(variable().data.to_vec())])
        .unwrap();
    let app = TestAppContext::build_with_text_system(base.dispatcher.clone(), None, engine.clone());
    let asked = RefCell::new(Vec::new());
    app.update(|cx| {
        provide_from(&family.into(), &BTreeSet::from([BOLD]), cx, |weight| {
            asked.borrow_mut().push(weight);
            system(weight)
        });
    });
    (asked.into_inner(), letter(&*engine, BOLD))
}

/// Faces of one weight each, as Noto Sans has on KDE's desktops, a bold face
/// beside the variable file and a family gpui has no face of add nothing:
/// gpui draws what it drew. A face added there would take the place of the
/// system's own.
#[gpui::test]
fn a_family_with_its_own_weights_is_left_alone(base: &mut TestAppContext) {
    let source = variable();
    let of_its_own = |weight: u16| SystemFace {
        data: instance(&source.data, 0, weight).unwrap().into(),
        weight,
        ..source.clone()
    };
    let (asked, drawn) = after(base, FAMILY, |weight| Some(of_its_own(weight)));
    assert_eq!(asked, [REGULAR]);
    assert!(is_laid(drawn, 400), "{drawn:?}");

    let (asked, drawn) = after(base, FAMILY, |weight| match weight {
        BOLD => Some(of_its_own(BOLD)),
        _ => Some(source.clone()),
    });
    assert_eq!(asked, [REGULAR, BOLD]);
    assert!(is_laid(drawn, 400), "{drawn:?}");

    let (asked, drawn) = after(base, "Native Theme Trial, not installed", |_| None);
    assert!(asked.is_empty(), "{asked:?}");
    assert!(is_laid(drawn, 400), "{drawn:?}");
}

/// Where gpui has a bold face of the family, nothing is asked of the system,
/// whose fonts would be loaded for it at the start of every application, and
/// nothing under a later theme either.
#[gpui::test]
fn a_bold_face_gpui_has_is_told_without_the_system(base: &mut TestAppContext) {
    let engine = engine();
    let source = variable();
    let bold = instance(&source.data, 0, BOLD);
    let added = [Some(source.data.to_vec()), bold, file(&tables_of("Arial"))];
    let added: Vec<Cow<'static, [u8]>> = added.into_iter().flatten().map(Cow::Owned).collect();
    assert_eq!(added.len(), 3, "precondition");
    assert!(engine.add_fonts(added).is_ok(), "precondition");

    let app = TestAppContext::build_with_text_system(base.dispatcher.clone(), None, engine);
    let asked = RefCell::new(Vec::new());
    for weights in [BTreeSet::from([BOLD]), BTreeSet::from([BOLD, 800])] {
        app.update(|cx| {
            provide_from(&FAMILY.into(), &weights, cx, |weight| {
                asked.borrow_mut().push(weight);
                Some(source.clone())
            });
        });
    }
    let asked = asked.into_inner();
    assert!(asked.is_empty(), "{asked:?}");
}

/// How long the first `apply` waits for the bold faces of a family the
/// system has as a variable file, each step by itself: run by hand, in a
/// debug and in a release build, and read.
///
/// `cargo test -p native-theme-gpui --lib bold_faces::tests::timing --
/// --ignored --nocapture`, with `--release` before the `--` for the other;
/// `TIMED_FAMILY` names another family than Adwaita Sans.
#[test]
#[ignore = "a timing to be read, of a family the system has to have"]
fn timing() {
    let family = std::env::var("TIMED_FAMILY").unwrap_or_else(|_| "Adwaita Sans".into());
    let system = |weight: u16| system_face(&family, weight, FontStyle::Normal);
    let timed = |what: &str, since: Instant| println!("{:>10.1?}  {what}", since.elapsed());

    let engine = engine();
    let text = gpui::TextSystem::new(engine.clone());
    let since = Instant::now();
    let names = text.all_font_names();
    let own = has_bold(&text, &family.clone().into(), &names);
    timed("asking gpui for a bold face of its own", since);
    println!("            {family}: gpui has one: {own}");

    let since = Instant::now();
    let face = system(REGULAR);
    timed("loading the system's fonts, the regular face read", since);
    assert!(face.is_some(), "{family} is not installed");
    for weights in [&[BOLD][..], &[BOLD, 800]] {
        let since = Instant::now();
        let faces = written(weights, system);
        timed(&format!("writing {weights:?}"), since);
        let sizes: Vec<usize> = faces.iter().map(|face| face.len()).collect();
        println!("            bytes of each: {sizes:?}");
        let since = Instant::now();
        let added = text.add_fonts(faces);
        timed("adding them to gpui", since);
        assert!(added.is_ok());
    }
}

/// Lines of `family` at 400, 700 and 800, in letters it has and in Arabic
/// and Chinese, which another family gives.
struct Scripts {
    family: gpui::SharedString,
}

impl gpui::Render for Scripts {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::{ParentElement as _, Styled as _};
        let line = |weight: u16, size: f32| {
            gpui::div()
                .text_size(px(size))
                .font_weight(FontWeight(f32::from(weight)))
                .child("Save all 123 | حفظ الكل | 全部保存 | Save")
        };
        gpui::div()
            .size_full()
            .p(px(8.))
            .bg(gpui::white())
            .text_color(gpui::black())
            .font_family(self.family.clone())
            .children([15., 30.].into_iter().flat_map(|size| {
                [REGULAR, BOLD, 800]
                    .into_iter()
                    .map(move |weight| line(weight, size))
            }))
    }
}

/// Two pictures of bold labels in the scripts the interface's family lacks,
/// without the faces written and with them, `without.png` and `with.png` in
/// the folder `SCRIPTS_FOLDER` names: run by hand and looked at, whether the
/// Arabic and the Chinese letters come from another font with them or stand
/// wider apart. No window is opened.
#[test]
#[ignore = "two pictures to be looked at, which need a GPU and the system's fonts"]
fn scripts_the_family_lacks() {
    use gpui::AppContext as _;
    let folder = std::env::var_os("SCRIPTS_FOLDER").expect("SCRIPTS_FOLDER names a folder");
    let family: gpui::SharedString = "Adwaita Sans".into();
    for (name, weights) in [("without", &[][..]), ("with", &[BOLD, 800])] {
        let mut cx = gpui::HeadlessAppContext::with_platform(
            engine(),
            Arc::new(()),
            gpui::platform::current_headless_renderer,
        );
        cx.update(|cx| {
            let weights = weights.iter().copied().collect();
            provide_from(&family, &weights, cx, |weight| {
                system_face(&family, weight, FontStyle::Normal)
            });
        });
        let root = Scripts {
            family: family.clone(),
        };
        let handle = cx
            .open_window(gpui::size(px(760.), px(280.)), |_, cx| cx.new(|_| root))
            .expect("a headless window");
        cx.simulate_window_scale_factor_change(handle.into(), 2.);
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .expect("a drawn frame");
        let image = cx.capture_screenshot(handle.into()).expect("a picture");
        let place = std::path::Path::new(&folder).join(name);
        image.save(place.with_extension("png")).expect("a file");
    }
}

/// What a theme letters in is asked for beside the bold weight: libadwaita's
/// titles stand at 800, and without the theme's they would be drawn at 700.
/// The 500 and 600 of gpui-component's own widgets are not: a face of them
/// would take a letter the family lacks from a family that happens to have
/// that weight.
#[test]
fn a_theme_s_own_weights_are_asked_for() {
    let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let weights = [REGULAR, BOLD, 800];
    assert_eq!(weights_of(&r), BTreeSet::from(weights));
    r.typography.body.weight = 300;
    assert!(weights_of(&r).contains(&300));
}
