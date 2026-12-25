//! The macOS probe's calls that objc2-app-kit 0.3 marks `unsafe`, each in a
//! block of its own; the rest of the probe (`../macos.rs`) has none.

// Objective-C FFI via objc2 -- no safe alternative.
#![allow(unsafe_code)]

use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObjectProtocol};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAnimationContext, NSBackingStoreType, NSBezierPath, NSBitmapFormat, NSBitmapImageFileType,
    NSBitmapImageRep, NSButton, NSCell, NSColor, NSColorSpace, NSControlTextEditingDelegate,
    NSDeviceRGBColorSpace, NSFont, NSFontFeatureSettingsAttribute, NSFontSlantTrait,
    NSFontTextStyle, NSFontTextStyleBody, NSFontTextStyleCallout, NSFontTextStyleCaption1,
    NSFontTextStyleCaption2, NSFontTextStyleFootnote, NSFontTextStyleHeadline,
    NSFontTextStyleLargeTitle, NSFontTextStyleSubheadline, NSFontTextStyleTitle1,
    NSFontTextStyleTitle2, NSFontTextStyleTitle3, NSFontTraitsAttribute, NSFontVariationAttribute,
    NSFontWeightBlack, NSFontWeightBold, NSFontWeightHeavy, NSFontWeightLight, NSFontWeightMedium,
    NSFontWeightRegular, NSFontWeightSemibold, NSFontWeightThin, NSFontWeightTrait,
    NSFontWeightUltraLight, NSFontWidthTrait, NSImageView, NSLayoutManager,
    NSOutlineViewDataSource, NSOutlineViewDelegate, NSPanel, NSResponder, NSTableCellView,
    NSTableColumn, NSTableView, NSTableViewDataSource, NSTableViewDelegate, NSTextField, NSToolbar,
    NSToolbarDelegate, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem, NSView, NSWindow,
    NSWindowStyleMask,
};
use objc2_core_foundation::{
    CFArray, CFBundle, CFDictionary, CFNumber, CFRange, CFRetained, CFString, CFType,
};
use objc2_core_text::{CTFont, kCTFontOpticalSizeAttribute};
use objc2_foundation::{
    NSArray, NSBundle, NSDefaultRunLoopMode, NSDictionary, NSInteger, NSObject, NSRect,
    NSRunLoopMode, NSString,
};

/// `NSFontWeightRegular`.
pub(super) fn font_weight_regular() -> Result<f64, String> {
    // SAFETY: reads an AppKit `extern` CGFloat constant, as
    // native-theme/src/macos.rs does.
    Ok(unsafe { NSFontWeightRegular })
}

/// The nine `NSFontWeight` constants, lightest first, keyed by their short
/// names.
pub(super) fn font_weights() -> Result<[(&'static str, f64); 9], String> {
    // SAFETY: each reads an AppKit `extern` CGFloat constant.
    Ok(unsafe {
        [
            ("ultraLight", NSFontWeightUltraLight),
            ("thin", NSFontWeightThin),
            ("light", NSFontWeightLight),
            ("regular", NSFontWeightRegular),
            ("medium", NSFontWeightMedium),
            ("semibold", NSFontWeightSemibold),
            ("bold", NSFontWeightBold),
            ("heavy", NSFontWeightHeavy),
            ("black", NSFontWeightBlack),
        ]
    })
}

/// `NSToolbarFlexibleSpaceItemIdentifier`.
pub(super) fn toolbar_flexible_space_identifier() -> &'static NSString {
    // SAFETY: reads an AppKit `extern` NSString constant, as `font_weights`
    // reads its CGFloat ones.
    unsafe { NSToolbarFlexibleSpaceItemIdentifier }
}

/// `-[NSCell getPeriodicDelay:interval:]`: `(delay, interval)` in seconds.
pub(super) fn periodic_delay(cell: &NSCell) -> (f32, f32) {
    let mut delay: f32 = 0.0;
    let mut interval: f32 = 0.0;
    // SAFETY: both pointers come from live, aligned, initialised locals that
    // outlive the call, which only writes one float through each.
    unsafe {
        cell.getPeriodicDelay_interval(NonNull::from(&mut delay), NonNull::from(&mut interval));
    }
    (delay, interval)
}

/// `+[NSButton buttonWithTitle:target:action:]` with no target and no
/// action: the push button AppKit makes by default.
pub(super) fn standard_button(mtm: MainThreadMarker, title: &NSString) -> Retained<NSButton> {
    // SAFETY: a nil target and a NULL action, which the method documents as
    // allowed (the button then sends nothing).
    unsafe { NSButton::buttonWithTitle_target_action(title, None, None, mtm) }
}

/// The eleven `NSFontTextStyle` constants, keyed by their short names.
pub(super) fn text_styles() -> Result<[(&'static str, &'static NSFontTextStyle); 11], String> {
    // SAFETY: each reads an AppKit `extern` NSString constant.
    Ok(unsafe {
        [
            ("largeTitle", NSFontTextStyleLargeTitle),
            ("title1", NSFontTextStyleTitle1),
            ("title2", NSFontTextStyleTitle2),
            ("title3", NSFontTextStyleTitle3),
            ("headline", NSFontTextStyleHeadline),
            ("subheadline", NSFontTextStyleSubheadline),
            ("body", NSFontTextStyleBody),
            ("callout", NSFontTextStyleCallout),
            ("footnote", NSFontTextStyleFootnote),
            ("caption1", NSFontTextStyleCaption1),
            ("caption2", NSFontTextStyleCaption2),
        ]
    })
}

/// `+[NSFont preferredFontForTextStyle:options:]` with no options.
pub(super) fn preferred_font(style: &NSFontTextStyle) -> Result<Retained<NSFont>, String> {
    let options = NSDictionary::new();
    // SAFETY: a text style constant and an empty options dictionary, which
    // the method documents as allowed.
    Ok(unsafe { NSFont::preferredFontForTextStyle_options(style, &options) })
}

/// `(NSFontTraitsAttribute, NSFontWeightTrait)`.
pub(super) fn font_trait_keys() -> Result<(&'static NSString, &'static NSString), String> {
    // SAFETY: reads AppKit `extern` NSString constants, as
    // native-theme/src/macos.rs does.
    Ok(unsafe { (NSFontTraitsAttribute, NSFontWeightTrait) })
}

/// The font descriptor keys the probe reads: `NSFontSlantTrait` and
/// `NSFontWidthTrait` (in the traits dictionary), `NSFontVariationAttribute`
/// and `NSFontFeatureSettingsAttribute` (in the attributes).
pub(super) struct DescriptorKeys {
    pub(super) slant: &'static NSString,
    pub(super) width: &'static NSString,
    pub(super) variation: &'static NSString,
    pub(super) feature_settings: &'static NSString,
}

/// The descriptor keys of [`DescriptorKeys`].
pub(super) fn descriptor_keys() -> DescriptorKeys {
    // SAFETY: each reads an AppKit `extern` NSString constant.
    unsafe {
        DescriptorKeys {
            slant: NSFontSlantTrait,
            width: NSFontWidthTrait,
            variation: NSFontVariationAttribute,
            feature_settings: NSFontFeatureSettingsAttribute,
        }
    }
}

/// `kCTFontOpticalSizeAttribute`.
pub(super) fn ct_optical_size_key() -> &'static CFString {
    // SAFETY: reads a Core Text `extern` CFString constant.
    unsafe { kCTFontOpticalSizeAttribute }
}

/// The symbol of the Core Text attribute key WebKit reads a font's CSS
/// weight by (`CTFontCopyAttribute`), which the SDK's headers do not
/// declare.
pub(super) const CT_CSS_WEIGHT_SYMBOL: &str = "kCTFontCSSWeightAttribute";

/// The `CFStringRef` Core Text exports as [`CT_CSS_WEIGHT_SYMBOL`], looked
/// up by name in the `com.apple.CoreText` bundle (`CFBundleGetDataPointerForName`),
/// or why it is not there.
pub(super) fn ct_css_weight_key() -> Result<&'static CFString, String> {
    let id = CFString::from_static_str("com.apple.CoreText");
    let bundle = CFBundle::bundle_with_identifier(Some(&id))
        .ok_or_else(|| "CFBundleGetBundleWithIdentifier(com.apple.CoreText) is NULL".to_owned())?;
    let name = CFString::from_static_str(CT_CSS_WEIGHT_SYMBOL);
    let symbol = bundle.data_pointer_for_name(Some(&name));
    if symbol.is_null() {
        return Err(format!("Core Text exports no {CT_CSS_WEIGHT_SYMBOL}"));
    }
    // SAFETY: the symbol is Core Text's exported `const CFStringRef`, as
    // WebKit declares it (Source/WebCore/PAL/pal/spi/cf/CoreTextSPI.h): a
    // non-null, aligned pointer to one pointer-sized global of the loaded
    // framework, written before the framework's initialisers return and
    // never after, so reading it here is reading an `extern` constant.
    let key: *const CFString = unsafe { *symbol.cast::<*const CFString>() };
    // SAFETY: a CFString the framework owns for the life of the process,
    // never mutated; `as_ref` returns `None` for NULL.
    unsafe { key.as_ref() }.ok_or_else(|| format!("{CT_CSS_WEIGHT_SYMBOL} is NULL"))
}

/// `CTFontCopyVariation` of `font`, toll-free bridged.
pub(super) fn ct_variation(font: &NSFont) -> Option<CFRetained<CFDictionary>> {
    let font: &CTFont = font.as_ref();
    // SAFETY: a live CTFont the call only reads; the copy it returns is
    // owned by the `CFRetained`.
    unsafe { font.variation() }
}

/// `CTFontCopyVariationAxes` of `font`.
pub(super) fn ct_variation_axes(font: &NSFont) -> Option<CFRetained<CFArray>> {
    let font: &CTFont = font.as_ref();
    // SAFETY: as for `ct_variation`.
    unsafe { font.variation_axes() }
}

/// `CTFontCopyFeatureSettings` of `font`.
pub(super) fn ct_feature_settings(font: &NSFont) -> Option<CFRetained<CFArray>> {
    let font: &CTFont = font.as_ref();
    // SAFETY: as for `ct_variation`.
    unsafe { font.feature_settings() }
}

/// `CTFontCopyAttribute` of `font` for `key`.
pub(super) fn ct_attribute(font: &NSFont, key: &CFString) -> Option<CFRetained<CFType>> {
    let font: &CTFont = font.as_ref();
    // SAFETY: a live CTFont and a CFString attribute key, both only read;
    // the copy it returns is owned by the `CFRetained`.
    unsafe { font.attribute(key) }
}

/// `-[NSLayoutManager lineFragmentRectForGlyphAtIndex:effectiveRange:]`
/// without the effective range.
pub(super) fn line_fragment_rect(layout: &NSLayoutManager, glyph: usize) -> NSRect {
    // SAFETY: a NULL effective-range pointer, which the method documents as
    // allowed.
    unsafe { layout.lineFragmentRectForGlyphAtIndex_effectiveRange(glyph, std::ptr::null_mut()) }
}

/// A text view's TextKit 1 objects: its layout manager, text container and
/// text storage. Asking for the layout manager moves a TextKit 2 view to
/// TextKit 1 for good.
pub(super) struct TextKit {
    pub(super) layout: Retained<NSLayoutManager>,
    pub(super) container: Retained<objc2_app_kit::NSTextContainer>,
    pub(super) storage: Retained<objc2_app_kit::NSTextStorage>,
}

/// `view`'s TextKit 1 objects, or which one is nil.
pub(super) fn text_kit(view: &objc2_app_kit::NSTextView) -> Result<TextKit, String> {
    // SAFETY: getters that only read; each object they return is retained
    // by its `Retained`, so it outlives any change the caller makes to the
    // view.
    let (layout, container, storage) = unsafe {
        (
            view.layoutManager(),
            view.textContainer(),
            view.textStorage(),
        )
    };
    Ok(TextKit {
        layout: layout.ok_or_else(|| "layoutManager is nil".to_owned())?,
        container: container.ok_or_else(|| "textContainer is nil".to_owned())?,
        storage: storage.ok_or_else(|| "textStorage is nil".to_owned())?,
    })
}

/// The rectangle (in the text container's coordinates) of the glyphs of
/// the characters `range`.
pub(super) fn char_range_rect(kit: &TextKit, range: objc2_foundation::NSRange) -> NSRect {
    // SAFETY: a NULL actual-range pointer, which the method documents as
    // allowed.
    let glyphs = unsafe {
        kit.layout
            .glyphRangeForCharacterRange_actualCharacterRange(range, std::ptr::null_mut())
    };
    kit.layout
        .boundingRectForGlyphRange_inTextContainer(glyphs, &kit.container)
}

/// The layout manager's `NSSpellingStateAttributeName` temporary attribute
/// at character `index`: its integer, `None` where it is not set.
pub(super) fn spelling_state(kit: &TextKit, index: usize) -> Option<NSInteger> {
    // SAFETY: reads an AppKit `extern` NSString constant, as `bindgen`
    // documents for statics; a NULL effective-range pointer, which the
    // method documents as allowed; the value is only read.
    let value = unsafe {
        kit.layout
            .temporaryAttribute_atCharacterIndex_effectiveRange(
                objc2_app_kit::NSSpellingStateAttributeName,
                index,
                std::ptr::null_mut(),
            )
    }?;
    value
        .downcast_ref::<objc2_foundation::NSNumber>()
        .map(objc2_foundation::NSNumber::integerValue)
}

/// `NSLinkAttributeName` with `url` added to the characters `range` of the
/// text storage.
pub(super) fn add_link(
    kit: &TextKit,
    url: &objc2_foundation::NSURL,
    range: objc2_foundation::NSRange,
) {
    // SAFETY: reads an AppKit `extern` NSString constant; an NSURL is the
    // value NSAttributedString.h documents for the link attribute, and the
    // range lies inside the storage (the caller found it in the string).
    unsafe {
        kit.storage
            .addAttribute_value_range(objc2_app_kit::NSLinkAttributeName, url, range);
    }
}

/// `text` as an attributed string with `NSLinkAttributeName` of `url` over
/// all of it (Apple's QA1487: a link in a text field).
pub(super) fn link_string(
    text: &NSString,
    url: &objc2_foundation::NSURL,
) -> Retained<objc2_foundation::NSAttributedString> {
    let string = objc2_foundation::NSMutableAttributedString::initWithString(
        objc2_foundation::NSMutableAttributedString::alloc(),
        text,
    );
    let range = objc2_foundation::NSRange::new(0, string.length());
    // SAFETY: reads an AppKit `extern` NSString constant; an NSURL is the
    // value NSAttributedString.h documents for the link attribute; the
    // range is the whole string.
    unsafe { string.addAttribute_value_range(objc2_app_kit::NSLinkAttributeName, url, range) };
    Retained::into_super(string)
}

/// `-[NSTextView setMarkedText:selectedRange:replacementRange:]` with the
/// plain string `text`, as an input method sends it.
pub(super) fn set_marked_text(
    view: &objc2_app_kit::NSTextView,
    text: &NSString,
    selected: objc2_foundation::NSRange,
    replacement: objc2_foundation::NSRange,
) {
    use objc2_app_kit::NSTextInputClient;
    // SAFETY: NSTextInputClient.h documents the string as an NSString or an
    // NSAttributedString; the ranges are inside the text or NSNotFound.
    unsafe { view.setMarkedText_selectedRange_replacementRange(text, selected, replacement) };
}

/// `-[NSTextView checkTextInDocument:]` with no sender.
pub(super) fn check_text(view: &objc2_app_kit::NSTextView) {
    // SAFETY: an action method; a nil sender is what a programmatic call
    // passes.
    unsafe { view.checkTextInDocument(None) };
}

/// A Core Animation animation's `duration` and `timingFunction`, each
/// `None` where the object does not answer it.
pub(super) fn animation_parts(animation: &AnyObject) -> (Option<f64>, Option<Retained<AnyObject>>) {
    let class = animation.class();
    let duration = class.responds_to(sel!(duration)).then(|| {
        // SAFETY: the receiver responds to `duration`, CAMediaTiming's
        // CFTimeInterval (a double) property getter; nothing is mutated.
        let d: f64 = unsafe { msg_send![animation, duration] };
        d
    });
    let timing = if class.responds_to(sel!(timingFunction)) {
        // SAFETY: the receiver responds to `timingFunction`, CAAnimation's
        // nullable CAMediaTimingFunction property getter; nothing is
        // mutated.
        let f: Option<Retained<AnyObject>> = unsafe { msg_send![animation, timingFunction] };
        f
    } else {
        None
    };
    (duration, timing)
}

/// `-[NSProgressIndicator startAnimation:]` with no sender.
pub(super) fn start_animation(indicator: &objc2_app_kit::NSProgressIndicator) {
    // SAFETY: an action-style method; a nil sender is what a programmatic
    // call passes.
    unsafe { indicator.startAnimation(None) };
}

/// A token field's tokens: its object value an array of strings, as
/// NSTokenField.h documents it.
pub(super) fn set_tokens(field: &objc2_app_kit::NSTokenField, tokens: &NSArray<NSString>) {
    let value: &AnyObject = tokens.as_ref();
    // SAFETY: NSTokenField's object value is an NSArray of its represented
    // objects, strings by default (NSTokenField.h).
    unsafe { field.setObjectValue(Some(value)) };
}

/// `-[NSOutlineView setOutlineTableColumn:]`.
pub(super) fn set_outline_column(outline: &objc2_app_kit::NSOutlineView, column: &NSTableColumn) {
    // SAFETY: the column is one of the outline view's own columns, which the
    // outline view retains; the property is unretained.
    unsafe { outline.setOutlineTableColumn(Some(column)) };
}

/// `-[NSOutlineView expandItem:expandChildren:]` of every root, the
/// children too.
pub(super) fn expand_all(outline: &objc2_app_kit::NSOutlineView) {
    // SAFETY: a nil item is the root, which the method documents as
    // allowed; the data source answers for every item it handed out.
    unsafe { outline.expandItem_expandChildren(None, true) };
}

/// `-description` of any object.
pub(super) fn describe(object: &AnyObject) -> String {
    // SAFETY: every object descends from NSObject or NSProxy, both of which
    // answer `description` with an NSString; nothing is mutated.
    let text: Option<Retained<NSString>> = unsafe { msg_send![object, description] };
    text.map_or_else(|| "nil".to_owned(), |t| t.to_string())
}

/// `-[NSComboBox addItemWithObjectValue:]`: `title` as the list's next item.
pub(super) fn combo_add_item(combo: &objc2_app_kit::NSComboBox, title: &NSString) {
    // SAFETY: a combo box without a data source keeps its items as objects
    // it shows through their description; an NSString is the documented
    // item type.
    unsafe { combo.addItemWithObjectValue(title) };
}

/// `-[NSTableCellView setTextField:]`: `field`, a subview of `cell`, as its
/// text field.
pub(super) fn set_text_field(cell: &NSTableCellView, field: &NSTextField) {
    // SAFETY: the outlet is unretained; `field` is a subview of `cell`, so
    // the view hierarchy keeps it alive as long as the cell, and the
    // `TableSource` that hands the cell out holds both.
    unsafe { cell.setTextField(Some(field)) };
}

/// `-[NSTableCellView setImageView:]`: `view`, a subview of `cell`, as its
/// image view.
pub(super) fn set_image_view(cell: &NSTableCellView, view: &NSImageView) {
    // SAFETY: the outlet is unretained; `view` is a subview of `cell`, so
    // the view hierarchy keeps it alive as long as the cell, and the
    // `TableSource` that hands the cell out holds both.
    unsafe { cell.setImageView(Some(view)) };
}

/// A borderless, buffered, non-deferred NSWindow that is never ordered
/// front and not released on close.
pub(super) fn offscreen_window(
    mtm: MainThreadMarker,
    frame: NSRect,
) -> Result<Retained<NSWindow>, String> {
    // SAFETY: `initWithContentRect:styleMask:backing:defer:` with a plain
    // rect, a valid style mask and backing type; the result is owned by the
    // returned `Retained`.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: the window is never closed and `Retained` owns it; not
    // releasing it on close keeps that ownership the only one (objc2's
    // documented pattern for NSWindow).
    unsafe { window.setReleasedWhenClosed(false) };
    Ok(window)
}

/// A titled, closable, miniaturizable, resizable, buffered, non-deferred
/// NSWindow, not released on close, for the probe to order front and make
/// key: the three traffic lights draw their key-window colours.
pub(super) fn titled_window(
    mtm: MainThreadMarker,
    frame: NSRect,
) -> Result<Retained<NSWindow>, String> {
    // SAFETY: `initWithContentRect:styleMask:backing:defer:` with a plain
    // rect, a valid style mask and backing type; the result is owned by the
    // returned `Retained`.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable
                | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: `Retained` owns the window, and the probe closes it before the
    // `Retained` is dropped; not releasing it on close keeps that ownership
    // the only one (objc2's documented pattern for NSWindow).
    unsafe { window.setReleasedWhenClosed(false) };
    Ok(window)
}

/// A titled panel (NSPanel, the titled window's style mask), not released
/// on close: a window that can be key but never main.
pub(super) fn titled_panel(
    mtm: MainThreadMarker,
    frame: NSRect,
) -> Result<Retained<NSPanel>, String> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable
            | NSWindowStyleMask::Resizable,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: as for `titled_window`: `Retained` owns the panel and the
    // probe closes it before dropping it.
    unsafe { panel.setReleasedWhenClosed(false) };
    Ok(panel)
}

/// `-[NSView superview]`.
pub(super) fn superview(view: &NSView) -> Option<Retained<NSView>> {
    // SAFETY: a getter that only reads; the superview it returns is
    // retained by the `Retained`, so it outlives any change to the view
    // hierarchy the caller makes.
    unsafe { view.superview() }
}

/// The process that owns window `number` (`kCGWindowOwnerPID` of its
/// `CGWindowListCopyWindowInfo` entry); an error where the window server
/// lists no such window or the entry has no owner.
pub(super) fn window_owner_pid(number: isize) -> Result<i64, String> {
    let (id, entry) = window_entry(number)?;
    // SAFETY: reads a CoreGraphics `extern` CFString constant.
    let key = unsafe { objc2_core_graphics::kCGWindowOwnerPID };
    entry
        .get(key)
        .and_then(|value| value.downcast::<CFNumber>().ok())
        .and_then(|pid| pid.as_i64())
        .ok_or_else(|| format!("window {id}'s entry has no kCGWindowOwnerPID number"))
}

/// Window `number` as the window server lists it (its
/// `CGWindowListCopyWindowInfo` entry): its owner's name
/// (`kCGWindowOwnerName`), its layer (`kCGWindowLayer`) and its bounds
/// (`kCGWindowBounds`, in Quartz's global display points), each said to be
/// missing where the entry lacks it; an error where the window server lists
/// no such window.
pub(super) fn window_info(number: isize) -> Result<String, String> {
    let (id, entry) = window_entry(number)?;
    // SAFETY: reads CoreGraphics `extern` CFString constants.
    let (owner_key, layer_key, bounds_key) = unsafe {
        (
            objc2_core_graphics::kCGWindowOwnerName,
            objc2_core_graphics::kCGWindowLayer,
            objc2_core_graphics::kCGWindowBounds,
        )
    };
    let owner = entry
        .get(owner_key)
        .and_then(|value| value.downcast::<CFString>().ok())
        .map_or_else(
            || "no kCGWindowOwnerName string".to_owned(),
            |name| format!("owner \"{name}\""),
        );
    let layer = entry
        .get(layer_key)
        .and_then(|value| value.downcast::<CFNumber>().ok())
        .and_then(|layer| layer.as_i64())
        .map_or_else(
            || "no kCGWindowLayer number".to_owned(),
            |layer| format!("layer {layer}"),
        );
    let bounds = entry
        .get(bounds_key)
        .and_then(|value| value.downcast::<CFDictionary>().ok())
        .and_then(|bounds| {
            // SAFETY: CGWindow.h documents kCGWindowBounds' value as a
            // CFDictionary of CGRectCreateDictionaryRepresentation, whose
            // keys are CFStrings; each value read is checked by `downcast`
            // before it is used.
            let bounds =
                unsafe { CFRetained::cast_unchecked::<CFDictionary<CFString, CFType>>(bounds) };
            ["X", "Y", "Width", "Height"]
                .iter()
                .map(|key| {
                    bounds
                        .get(&CFString::from_static_str(key))
                        .and_then(|value| value.downcast::<CFNumber>().ok())
                        .and_then(|n| n.as_f64())
                })
                .collect::<Option<Vec<f64>>>()
        })
        .map_or_else(
            || "no kCGWindowBounds X, Y, Width and Height numbers".to_owned(),
            |b| format!("bounds {b:?} (Quartz x, y, width, height)"),
        );
    Ok(format!("window {id}: {owner}, {layer}, {bounds}"))
}

/// Window `number`'s `CGWindowListCopyWindowInfo` entry, with its id; an
/// error where the window server lists no such window.
fn window_entry(
    number: isize,
) -> Result<(u32, CFRetained<CFDictionary<CFString, CFType>>), String> {
    let id = u32::try_from(number).map_err(|e| format!("window number {number}: {e}"))?;
    let list = objc2_core_graphics::CGWindowListCopyWindowInfo(
        objc2_core_graphics::CGWindowListOption::OptionIncludingWindow,
        id,
    )
    .ok_or_else(|| format!("CGWindowListCopyWindowInfo({id}) is NULL"))?;
    // SAFETY: CGWindow.h documents the array's elements as CFDictionary
    // objects whose keys are the kCGWindow* CFString constants; each value
    // read is checked by `downcast` before it is used.
    let list =
        unsafe { CFRetained::cast_unchecked::<CFArray<CFDictionary<CFString, CFType>>>(list) };
    let entry = list
        .get(0)
        .ok_or_else(|| format!("the window server lists no window {id}"))?;
    Ok((id, entry))
}

/// One on-screen window as the window server lists it
/// (`CGWindowListCopyWindowInfo`): each field `None` where its entry lacks
/// the key.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct WindowRow {
    /// `kCGWindowNumber`.
    pub(super) number: Option<i64>,
    /// `kCGWindowOwnerPID`.
    pub(super) owner_pid: Option<i64>,
    /// `kCGWindowLayer`.
    pub(super) layer: Option<i64>,
    /// `kCGWindowName` (only where the probe may read window names).
    pub(super) name: Option<String>,
    /// `kCGWindowAlpha`.
    pub(super) alpha: Option<f64>,
    /// `kCGWindowBounds`: x, y, width, height in Quartz's global display
    /// points.
    pub(super) bounds: Option<[f64; 4]>,
}

/// Every on-screen window the window server lists
/// (`kCGWindowListOptionOnScreenOnly`), front to back, or why there is no
/// list.
pub(super) fn on_screen_windows() -> Result<Vec<WindowRow>, String> {
    let list = objc2_core_graphics::CGWindowListCopyWindowInfo(
        objc2_core_graphics::CGWindowListOption::OptionOnScreenOnly,
        0,
    )
    .ok_or_else(|| "CGWindowListCopyWindowInfo(onScreenOnly) is NULL".to_owned())?;
    // SAFETY: as in `window_entry`: the array's elements are CFDictionary
    // objects keyed by the kCGWindow* CFString constants, and each value read
    // is checked by `downcast` before it is used.
    let list =
        unsafe { CFRetained::cast_unchecked::<CFArray<CFDictionary<CFString, CFType>>>(list) };
    // SAFETY: reads CoreGraphics `extern` CFString constants.
    let (number_key, pid_key, layer_key, name_key, alpha_key, bounds_key) = unsafe {
        (
            objc2_core_graphics::kCGWindowNumber,
            objc2_core_graphics::kCGWindowOwnerPID,
            objc2_core_graphics::kCGWindowLayer,
            objc2_core_graphics::kCGWindowName,
            objc2_core_graphics::kCGWindowAlpha,
            objc2_core_graphics::kCGWindowBounds,
        )
    };
    let mut rows = Vec::new();
    for i in 0..list.len() {
        let Some(entry) = list.get(i) else {
            continue;
        };
        let number = |key: &CFString| {
            entry
                .get(key)
                .and_then(|value| value.downcast::<CFNumber>().ok())
        };
        let bounds = entry
            .get(bounds_key)
            .and_then(|value| value.downcast::<CFDictionary>().ok())
            .and_then(|bounds| {
                // SAFETY: as in `window_info`: kCGWindowBounds' value is a
                // CFDictionary keyed by CFStrings, each value checked by
                // `downcast`.
                let bounds =
                    unsafe { CFRetained::cast_unchecked::<CFDictionary<CFString, CFType>>(bounds) };
                let mut b = [0.0_f64; 4];
                for (slot, key) in b.iter_mut().zip(["X", "Y", "Width", "Height"]) {
                    *slot = bounds
                        .get(&CFString::from_static_str(key))
                        .and_then(|value| value.downcast::<CFNumber>().ok())
                        .and_then(|n| n.as_f64())?;
                }
                Some(b)
            });
        rows.push(WindowRow {
            number: number(number_key).and_then(|n| n.as_i64()),
            owner_pid: number(pid_key).and_then(|n| n.as_i64()),
            layer: number(layer_key).and_then(|n| n.as_i64()),
            name: entry
                .get(name_key)
                .and_then(|value| value.downcast::<CFString>().ok())
                .map(|name| name.to_string()),
            alpha: number(alpha_key).and_then(|n| n.as_f64()),
            bounds,
        });
    }
    Ok(rows)
}

/// `NSDefaultRunLoopMode`, the mode the probe pumps its events in.
pub(super) fn default_run_loop_mode() -> &'static NSRunLoopMode {
    // SAFETY: reads a Foundation `extern` NSString constant.
    unsafe { NSDefaultRunLoopMode }
}

/// An 8-bit RGBA NSBitmapImageRep of `width` x `height` pixels that owns
/// its buffer.
pub(super) fn rgba_bitmap(
    width: isize,
    height: isize,
) -> Result<Retained<NSBitmapImageRep>, String> {
    // SAFETY: reads an AppKit `extern` NSString constant.
    let color_space = unsafe { NSDeviceRGBColorSpace };
    // SAFETY: NULL planes ask the rep to allocate and own its buffer; 8 bits
    // per sample, 4 samples with alpha, meshed; 0 row bytes and pixel bits
    // let AppKit compute them, as the method documents.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width,
            height,
            8,
            4,
            true,
            false,
            color_space,
            0,
            0,
        )
    };
    rep.ok_or_else(|| format!("initWithBitmapDataPlanes: is nil for {width} x {height}"))
}

/// The samples of the pixel at (`x`, `y`) of `rep`, a meshed 8-bit bitmap:
/// `samplesPerPixel` bytes from its buffer, as stored.
pub(super) fn pixel_bytes(rep: &NSBitmapImageRep, x: isize, y: isize) -> Result<Vec<u8>, String> {
    if rep.isPlanar() {
        return Err("the bitmap is planar".to_owned());
    }
    if rep.bitsPerSample() != 8 {
        return Err(format!("{} bits per sample", rep.bitsPerSample()));
    }
    let (wide, high) = (rep.pixelsWide(), rep.pixelsHigh());
    if !(0..wide).contains(&x) || !(0..high).contains(&y) {
        return Err(format!("({x}, {y}) is outside {wide} x {high} px"));
    }
    let row = rep.bytesPerRow();
    let samples = rep.samplesPerPixel();
    let pixel = rep
        .bitsPerPixel()
        .checked_div(8)
        .ok_or_else(|| "no pixel size".to_owned())?;
    if samples > pixel {
        return Err(format!("{samples} samples in {pixel} bytes a pixel"));
    }
    let to_usize = |v: isize| usize::try_from(v).map_err(|_| format!("{v} is negative"));
    let len = to_usize(
        row.checked_mul(high)
            .ok_or_else(|| "the buffer's size overflows".to_owned())?,
    )?;
    let start = to_usize(
        y.checked_mul(row)
            .and_then(|o| x.checked_mul(pixel).and_then(|p| o.checked_add(p)))
            .ok_or_else(|| "the pixel's offset overflows".to_owned())?,
    )?;
    let end = start
        .checked_add(to_usize(samples)?)
        .ok_or_else(|| "the pixel's end overflows".to_owned())?;
    let data = rep.bitmapData();
    if data.is_null() {
        return Err("bitmapData is NULL".to_owned());
    }
    // SAFETY: a meshed (non-planar) rep keeps its pixels in one buffer of
    // bytesPerRow x pixelsHigh bytes at bitmapData, owned by `rep`, which
    // outlives this borrow; nothing writes to it while the slice lives.
    let buffer = unsafe { std::slice::from_raw_parts(data, len) };
    buffer
        .get(start..end)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("bytes {start}..{end} lie outside the {len} byte buffer"))
}

/// A copy of `rep`'s buffer, a meshed 8-bit bitmap: `bytesPerRow` x
/// `pixelsHigh` bytes, as stored.
pub(super) fn bitmap_buffer(rep: &NSBitmapImageRep) -> Result<Vec<u8>, String> {
    if rep.isPlanar() {
        return Err("the bitmap is planar".to_owned());
    }
    if rep.bitsPerSample() != 8 {
        return Err(format!("{} bits per sample", rep.bitsPerSample()));
    }
    let len = rep
        .bytesPerRow()
        .checked_mul(rep.pixelsHigh())
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| "the buffer's size overflows or is negative".to_owned())?;
    let data = rep.bitmapData();
    if data.is_null() {
        return Err("bitmapData is NULL".to_owned());
    }
    // SAFETY: a meshed (non-planar) rep keeps its pixels in one buffer of
    // bytesPerRow x pixelsHigh bytes at bitmapData, owned by `rep`, which
    // outlives this borrow; nothing writes to it while the slice lives.
    let buffer = unsafe { std::slice::from_raw_parts(data, len) };
    Ok(buffer.to_vec())
}

/// `pixels`, 8-bit RGBA with straight (not premultiplied) alpha, rows top to
/// bottom, `width` x `height`, encoded as PNG, tagged sRGB.
pub(super) fn rgba_png(width: usize, height: usize, pixels: &[u8]) -> Result<Vec<u8>, String> {
    let row = width
        .checked_mul(4)
        .ok_or_else(|| "the row's size overflows".to_owned())?;
    let len = row
        .checked_mul(height)
        .ok_or_else(|| "the image's size overflows".to_owned())?;
    if pixels.len() != len {
        return Err(format!("{} bytes for {width} x {height} px", pixels.len()));
    }
    let to_isize = |v: usize| isize::try_from(v).map_err(|_| format!("{v} does not fit"));
    // SAFETY: reads an AppKit `extern` NSString constant.
    let color_space = unsafe { NSDeviceRGBColorSpace };
    // SAFETY: NULL planes ask the rep to allocate and own its buffer; 8 bits
    // per sample, 4 samples with alpha, meshed, straight alpha, and the row
    // and pixel sizes the buffer is filled by below.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            to_isize(width)?,
            to_isize(height)?,
            8,
            4,
            true,
            false,
            color_space,
            NSBitmapFormat::AlphaNonpremultiplied,
            to_isize(row)?,
            32,
        )
    }
    .ok_or_else(|| format!("initWithBitmapDataPlanes: is nil for {width} x {height}"))?;
    if usize::try_from(rep.bytesPerRow()).ok() != Some(row) {
        return Err(format!("bytesPerRow is {}, not {row}", rep.bytesPerRow()));
    }
    let data = rep.bitmapData();
    if data.is_null() {
        return Err("bitmapData is NULL".to_owned());
    }
    // SAFETY: the rep owns a buffer of bytesPerRow (checked to be `row`) x
    // `height` = `len` bytes at bitmapData; `rep` outlives the slice and
    // nothing else reads or writes the buffer while it lives.
    let buffer = unsafe { std::slice::from_raw_parts_mut(data, len) };
    buffer.copy_from_slice(pixels);
    let tagged = rep
        .bitmapImageRepByRetaggingWithColorSpace(&NSColorSpace::sRGBColorSpace())
        .unwrap_or(rep);
    png_data(&tagged)
}

/// What the toolbar delegate hands its toolbar: the items, made beforehand,
/// and the identifiers of those that can be selected.
pub(super) struct ToolbarItems {
    items: Vec<Retained<NSToolbarItem>>,
    selectable: Vec<Retained<NSString>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and `ToolbarDelegate`
    // does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeToolbarDelegate"]
    #[ivars = ToolbarItems]
    pub(super) struct ToolbarDelegate;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for ToolbarDelegate {}

    // SAFETY: each method's selector, argument and return types are
    // NSToolbarDelegate's (objc2-app-kit's `NSToolbarDelegate` trait).
    unsafe impl NSToolbarDelegate for ToolbarDelegate {
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_identifier(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            self.ivars()
                .items
                .iter()
                .find(|item| &*item.itemIdentifier() == identifier)
                .cloned()
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            self.identifiers()
        }

        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            self.identifiers()
        }

        #[unsafe(method_id(toolbarSelectableItemIdentifiers:))]
        fn selectable_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_retained_slice(&self.ivars().selectable)
        }
    }
);

impl ToolbarDelegate {
    /// A delegate that gives a toolbar `items`, in order.
    pub(super) fn new(
        mtm: MainThreadMarker,
        items: Vec<Retained<NSToolbarItem>>,
    ) -> Retained<Self> {
        Self::with_selectable(mtm, items, Vec::new())
    }

    /// A delegate that gives a toolbar `items`, in order, of which those
    /// whose identifiers are in `selectable` can be selected.
    pub(super) fn with_selectable(
        mtm: MainThreadMarker,
        items: Vec<Retained<NSToolbarItem>>,
        selectable: Vec<Retained<NSString>>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ToolbarItems { items, selectable });
        // SAFETY: NSObject's `init` on an allocated instance whose ivars are
        // set, as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), init] }
    }

    fn identifiers(&self) -> Retained<NSArray<NSString>> {
        let ids: Vec<Retained<NSString>> = self
            .ivars()
            .items
            .iter()
            .map(|item| item.itemIdentifier())
            .collect();
        NSArray::from_retained_slice(&ids)
    }
}

/// What the table source hands its table: the column identifiers, in
/// order, and per row one view per column, made beforehand.
pub(super) struct TableCells {
    columns: Vec<Retained<NSString>>,
    rows: Vec<Vec<Retained<NSView>>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and `TableSource`
    // does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeTableSource"]
    #[ivars = TableCells]
    pub(super) struct TableSource;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for TableSource {}

    // SAFETY: every method of the protocol is optional; none is implemented.
    unsafe impl NSControlTextEditingDelegate for TableSource {}

    // SAFETY: the method's selector, argument and return types are
    // NSTableViewDataSource's (objc2-app-kit's `NSTableViewDataSource`).
    unsafe impl NSTableViewDataSource for TableSource {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn number_of_rows(&self, _table: &NSTableView) -> NSInteger {
            NSInteger::try_from(self.ivars().rows.len()).unwrap_or(NSInteger::MAX)
        }
    }

    // SAFETY: the method's selector, argument and return types are
    // NSTableViewDelegate's (objc2-app-kit's `NSTableViewDelegate`).
    unsafe impl NSTableViewDelegate for TableSource {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn view_for(
            &self,
            _table: &NSTableView,
            column: Option<&NSTableColumn>,
            row: NSInteger,
        ) -> Option<Retained<NSView>> {
            self.ivars().view(column, row)
        }
    }
);

impl TableCells {
    /// The view for `column` in `row`, `None` outside the table.
    fn view(&self, column: Option<&NSTableColumn>, row: NSInteger) -> Option<Retained<NSView>> {
        let identifier = column?.identifier();
        let index = self.columns.iter().position(|c| **c == *identifier)?;
        let row = usize::try_from(row).ok()?;
        self.rows.get(row)?.get(index).cloned()
    }
}

impl TableSource {
    /// A data source and delegate that gives a view-based table `rows`, one
    /// view per column of `columns` in each.
    pub(super) fn new(
        mtm: MainThreadMarker,
        columns: Vec<Retained<NSString>>,
        rows: Vec<Vec<Retained<NSView>>>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TableCells { columns, rows });
        // SAFETY: NSObject's `init` on an allocated instance whose ivars are
        // set, as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), init] }
    }
}

/// Make `source` the data source and delegate of `table`, or, with `None`,
/// clear both.
pub(super) fn set_table_source(table: &NSTableView, source: Option<&TableSource>) {
    let data_source = source.map(objc2::runtime::ProtocolObject::from_ref);
    let delegate = source.map(objc2::runtime::ProtocolObject::from_ref);
    // SAFETY: both properties are weak; the caller keeps `source` alive
    // while the table can call it and clears both before dropping it.
    unsafe {
        table.setDataSource(data_source);
        table.setDelegate(delegate);
    }
}

/// `-[NSResponder setMenu:]`: `menu` as `view`'s context menu.
pub(super) fn set_context_menu(view: &NSView, menu: &objc2_app_kit::NSMenu) {
    // SAFETY: the property retains the menu (NSResponder.h); the menu is a
    // plain NSMenu the probe made on the main thread.
    unsafe { view.setMenu(Some(menu)) };
}

/// What an action counter counts.
pub(super) struct Counted {
    pub(super) actions: std::cell::Cell<u32>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and `ActionCounter`
    // does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeActionCounter"]
    #[ivars = Counted]
    pub(super) struct ActionCounter;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for ActionCounter {}

    impl ActionCounter {
        /// The action: one more counted.
        #[unsafe(method(count:))]
        fn count(&self, _sender: Option<&AnyObject>) {
            let c = &self.ivars().actions;
            c.set(c.get().saturating_add(1));
        }
    }
);

impl ActionCounter {
    pub(super) fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Counted {
            actions: std::cell::Cell::new(0),
        });
        // SAFETY: NSObject's `init` on an allocated instance whose ivars are
        // set, as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), init] }
    }
}

/// Point `control`'s action at `counter`'s `count:`.
pub(super) fn set_counter(control: &objc2_app_kit::NSControl, counter: &ActionCounter) {
    let target: &AnyObject = counter.as_ref();
    // SAFETY: the target is unretained: the caller keeps `counter` alive as
    // long as the control can send its action, and `count:` takes the
    // sender and returns void, as an action method does.
    unsafe {
        control.setTarget(Some(target));
        control.setAction(Some(sel!(count:)));
    }
}

/// One item of an outline source's tree: its object (an NSString, the
/// item the outline view is handed), its row view, whether it is a group
/// row, and its children's indices.
pub(super) struct OutlineNode {
    pub(super) item: Retained<NSString>,
    pub(super) view: Retained<NSView>,
    pub(super) group: bool,
    pub(super) children: Vec<usize>,
}

/// What the outline source hands its outline view: the nodes and the
/// roots' indices.
pub(super) struct OutlineTree {
    nodes: Vec<OutlineNode>,
    roots: Vec<usize>,
}

impl OutlineTree {
    /// The index of the node whose item is `item`.
    fn index(&self, item: &AnyObject) -> Option<usize> {
        self.nodes.iter().position(|n| {
            let object: &AnyObject = n.item.as_ref();
            std::ptr::eq(object, item)
        })
    }

    /// The children of `item`, the roots for none; none for an item that is
    /// not in the tree.
    fn children(&self, item: Option<&AnyObject>) -> &[usize] {
        match item {
            None => &self.roots,
            Some(item) => match self.index(item).and_then(|i| self.nodes.get(i)) {
                Some(node) => &node.children,
                None => &[],
            },
        }
    }
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and
    // `OutlineSource` does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeOutlineSource"]
    #[ivars = OutlineTree]
    pub(super) struct OutlineSource;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for OutlineSource {}

    // SAFETY: every method of the protocol is optional; none is implemented.
    unsafe impl NSControlTextEditingDelegate for OutlineSource {}

    // SAFETY: each method's selector, argument and return types are
    // NSOutlineViewDataSource's (objc2-app-kit's trait of that name).
    unsafe impl NSOutlineViewDataSource for OutlineSource {
        #[unsafe(method(outlineView:numberOfChildrenOfItem:))]
        fn number_of_children(
            &self,
            _outline: &objc2_app_kit::NSOutlineView,
            item: Option<&AnyObject>,
        ) -> NSInteger {
            NSInteger::try_from(self.ivars().children(item).len()).unwrap_or(NSInteger::MAX)
        }

        #[unsafe(method_id(outlineView:child:ofItem:))]
        fn child(
            &self,
            _outline: &objc2_app_kit::NSOutlineView,
            index: NSInteger,
            item: Option<&AnyObject>,
        ) -> Retained<AnyObject> {
            let tree = self.ivars();
            let node = usize::try_from(index)
                .ok()
                .and_then(|i| tree.children(item).get(i).copied())
                .and_then(|n| tree.nodes.get(n));
            match node {
                Some(node) => Retained::into_super(Retained::into_super(node.item.clone())),
                None => Retained::into_super(Retained::into_super(NSString::new())),
            }
        }

        #[unsafe(method(outlineView:isItemExpandable:))]
        fn expandable(&self, _outline: &objc2_app_kit::NSOutlineView, item: &AnyObject) -> bool {
            !self.ivars().children(Some(item)).is_empty()
        }
    }

    // SAFETY: each method's selector, argument and return types are
    // NSOutlineViewDelegate's (objc2-app-kit's trait of that name).
    unsafe impl NSOutlineViewDelegate for OutlineSource {
        #[unsafe(method_id(outlineView:viewForTableColumn:item:))]
        fn view_for(
            &self,
            _outline: &objc2_app_kit::NSOutlineView,
            _column: Option<&NSTableColumn>,
            item: &AnyObject,
        ) -> Option<Retained<NSView>> {
            let tree = self.ivars();
            tree.index(item)
                .and_then(|i| tree.nodes.get(i))
                .map(|n| n.view.clone())
        }

        #[unsafe(method(outlineView:isGroupItem:))]
        fn is_group(&self, _outline: &objc2_app_kit::NSOutlineView, item: &AnyObject) -> bool {
            let tree = self.ivars();
            tree.index(item)
                .and_then(|i| tree.nodes.get(i))
                .is_some_and(|n| n.group)
        }
    }
);

impl OutlineSource {
    /// A data source and delegate that gives a view-based outline view
    /// `nodes`, `roots` at its top level.
    pub(super) fn new(
        mtm: MainThreadMarker,
        nodes: Vec<OutlineNode>,
        roots: Vec<usize>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(OutlineTree { nodes, roots });
        // SAFETY: NSObject's `init` on an allocated instance whose ivars are
        // set, as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), init] }
    }
}

/// Make `source` the data source and delegate of `outline`, or, with
/// `None`, clear both.
pub(super) fn set_outline_source(
    outline: &objc2_app_kit::NSOutlineView,
    source: Option<&OutlineSource>,
) {
    let data_source = source.map(objc2::runtime::ProtocolObject::from_ref);
    let delegate = source.map(objc2::runtime::ProtocolObject::from_ref);
    // SAFETY: both properties are weak; the caller keeps `source` alive
    // while the outline view can call it and clears both before dropping
    // it.
    unsafe {
        outline.setDataSource(data_source);
        outline.setDelegate(delegate);
    }
}

/// `rep` encoded as PNG.
pub(super) fn png_data(rep: &NSBitmapImageRep) -> Result<Vec<u8>, String> {
    let properties = NSDictionary::new();
    // SAFETY: the PNG file type and an empty properties dictionary, which
    // the method documents as allowed.
    let data =
        unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties) };
    data.map(|d| d.to_vec())
        .ok_or_else(|| "representationUsingType:PNG is nil".to_owned())
}

// ── Frameworks the probe reads by name ─────────────────────────────────────

/// The text of the `NSString` constant `symbol` that the loaded framework
/// `bundle_id` exports, looked up with `CFBundleGetDataPointerForName`, or
/// why it is not there.
pub(super) fn exported_string(
    bundle_id: &'static str,
    symbol: &'static str,
) -> Result<String, String> {
    let id = CFString::from_static_str(bundle_id);
    let bundle = CFBundle::bundle_with_identifier(Some(&id))
        .ok_or_else(|| format!("CFBundleGetBundleWithIdentifier({bundle_id}) is NULL"))?;
    let name = CFString::from_static_str(symbol);
    let pointer = bundle.data_pointer_for_name(Some(&name));
    if pointer.is_null() {
        return Err(format!("{bundle_id} exports no {symbol}"));
    }
    // SAFETY: the symbol is the framework's exported `const` string
    // constant (`CA_EXTERN CAMediaTimingFunctionName const`, an NSString *,
    // toll-free bridged to CFStringRef): a non-null, aligned pointer to one
    // pointer-sized global of the loaded framework, written before its
    // initialisers return and never after, so this reads an `extern`
    // constant.
    let value: *const CFString = unsafe { *pointer.cast::<*const CFString>() };
    // SAFETY: a string the framework owns for the life of the process, never
    // mutated; `as_ref` returns `None` for NULL.
    let value = unsafe { value.as_ref() }.ok_or_else(|| format!("{symbol} is NULL"))?;
    Ok(value.to_string())
}

/// `+[CAMediaTimingFunction functionWithName:]` (QuartzCore, which AppKit
/// loads), or why there is none.
pub(super) fn timing_function(name: &NSString) -> Result<Retained<AnyObject>, String> {
    let class = AnyClass::get(c"CAMediaTimingFunction")
        .ok_or_else(|| "no class CAMediaTimingFunction".to_owned())?;
    // SAFETY: `functionWithName:` is a class method taking one NSString and
    // returning an instance (CAMediaTimingFunction.h:35); the name is one of
    // the framework's own constants' text; nothing is mutated.
    let function: Option<Retained<AnyObject>> = unsafe { msg_send![class, functionWithName: name] };
    function.ok_or_else(|| format!("functionWithName:{name} is nil"))
}

/// The four control points of a `CAMediaTimingFunction`
/// (`getControlPointAtIndex:values:`, indices 0 to 3), or why they cannot
/// be read.
pub(super) fn control_points(function: &AnyObject) -> Result<[[f32; 2]; 4], String> {
    if !function
        .class()
        .responds_to(sel!(getControlPointAtIndex:values:))
    {
        return Err("does not respond to getControlPointAtIndex:values:".to_owned());
    }
    let mut points = [[0f32; 2]; 4];
    for (index, point) in points.iter_mut().enumerate() {
        // SAFETY: the receiver responds to the selector, whose arguments
        // are a size_t index in 0..=3 and a pointer to two floats
        // (CAMediaTimingFunction.h:48): the pointer is to a live, aligned
        // [f32; 2] the call only writes.
        let () = unsafe {
            msg_send![function, getControlPointAtIndex: index, values: point.as_mut_ptr()]
        };
    }
    Ok(points)
}

/// `-[NSAnimationContext timingFunction]`, read by name: objc2-app-kit
/// declares it only with its QuartzCore feature.
pub(super) fn animation_timing_function(
    context: &NSAnimationContext,
) -> Option<Retained<AnyObject>> {
    // SAFETY: a property getter of NSAnimationContext (NSAnimationContext.h)
    // returning a nullable CAMediaTimingFunction; nothing is mutated.
    unsafe { msg_send![context, timingFunction] }
}

/// AVKit loaded from `/System/Library/Frameworks/AVKit.framework`, and an
/// `AVRoutePickerView` made with `new`, or why there is none.
pub(super) fn route_picker_view() -> Result<Retained<NSView>, String> {
    let path = NSString::from_str("/System/Library/Frameworks/AVKit.framework");
    let bundle =
        NSBundle::bundleWithPath(&path).ok_or_else(|| "bundleWithPath: AVKit is nil".to_owned())?;
    // SAFETY: loads the system's AVKit framework, as linking it would;
    // its initialisers are the OS's own.
    let loaded = unsafe { bundle.load() };
    if !loaded {
        return Err("AVKit's bundle load returned NO".to_owned());
    }
    let class = AnyClass::get(c"AVRoutePickerView")
        .ok_or_else(|| "no class AVRoutePickerView after loading AVKit".to_owned())?;
    // SAFETY: `new` on an NSView subclass (AVKitPlatformViewClass is NSView
    // on macOS, AVRoutePickerView.h), on the main thread, which the caller's
    // MainThreadMarker proves; the result is owned by the `Retained`.
    let view: Option<Retained<AnyObject>> = unsafe { msg_send![class, new] };
    let view = view.ok_or_else(|| "AVRoutePickerView new is nil".to_owned())?;
    view.downcast::<NSView>()
        .map_err(|_| "AVRoutePickerView is not an NSView".to_owned())
}

/// `-[AVRoutePickerView routePickerButtonColorForState:]`.
pub(super) fn route_picker_color(view: &NSView, state: NSInteger) -> Option<Retained<NSColor>> {
    // SAFETY: `view` is an AVRoutePickerView, whose method takes an
    // AVRoutePickerViewButtonState (NSInteger, 0 to 3, AVRoutePickerView.h:62-67)
    // and returns an NSColor (AVKitPlatformColorClass on macOS); nothing is
    // mutated.
    let color: Option<Retained<AnyObject>> =
        unsafe { msg_send![view, routePickerButtonColorForState: state] };
    color.and_then(|c| c.downcast::<NSColor>().ok())
}

/// `isRoutePickerButtonBordered` of an `AVRoutePickerView`.
pub(super) fn route_picker_bordered(view: &NSView) -> bool {
    // SAFETY: `view` is an AVRoutePickerView; the BOOL property's getter
    // (AVRoutePickerView.h:118-121) only reads.
    unsafe { msg_send![view, isRoutePickerButtonBordered] }
}

/// `setRoutePickerButtonBordered:` of an `AVRoutePickerView`.
pub(super) fn set_route_picker_bordered(view: &NSView, bordered: bool) {
    // SAFETY: `view` is an AVRoutePickerView; the BOOL property's setter
    // (AVRoutePickerView.h:118-121) changes only how the probe's own view
    // draws.
    unsafe { msg_send![view, setRoutePickerButtonBordered: bordered] }
}

// ── A plain focusable view ─────────────────────────────────────────────────

define_class!(
    // SAFETY: NSView has no subclassing requirements beyond its designated
    // initialiser, `initWithFrame:`, which `FocusView::new` calls; it has no
    // ivars and does not implement `Drop`.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeFocusView"]
    pub(super) struct FocusView;

    // SAFETY: each method's selector, argument and return types are
    // NSResponder's and NSView's (NSResponder.h, NSView.h: the focus ring
    // API, `drawFocusRingMask` and `focusRingMaskBounds`).
    impl FocusView {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(drawFocusRingMask))]
        fn draw_focus_ring_mask(&self) {
            NSBezierPath::fillRect(self.bounds());
        }

        #[unsafe(method(focusRingMaskBounds))]
        fn focus_ring_mask_bounds(&self) -> NSRect {
            self.bounds()
        }
    }
);

impl FocusView {
    /// A view that accepts first responder and whose focus ring mask is its
    /// bounds, NSView.h's way for a view to have AppKit draw its ring.
    pub(super) fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: NSView's designated initialiser on an allocated instance,
        // as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}

// ── Core Text's fallbacks ──────────────────────────────────────────────────

/// `CTFontCreateForString` of `font` over the whole of `text`: the font
/// Core Text draws it in, as its PostScript and family names.
pub(super) fn font_for_string(font: &NSFont, text: &str) -> (String, String) {
    let ct: &CTFont = font.as_ref();
    let string = CFString::from_str(text);
    let range = CFRange {
        location: 0,
        length: string.length(),
    };
    // SAFETY: a live CTFont (NSFont is toll-free bridged), a CFString and a
    // range within it; the font it returns is owned by the `CFRetained`.
    let substitute = unsafe { ct.for_string(&string, range) };
    // SAFETY: getters of a live CTFont returning owned copies.
    let names = unsafe { (substitute.post_script_name(), substitute.family_name()) };
    (names.0.to_string(), names.1.to_string())
}

/// `CTFontCopyDefaultCascadeListForLanguages` of `font` for `languages`
/// (BCP 47 tags, most preferred first), as the NSArray of font descriptors
/// it is toll-free bridged to.
pub(super) fn default_cascade(font: &NSFont, languages: &[&str]) -> Option<Retained<NSArray>> {
    let ct: &CTFont = font.as_ref();
    let tags: Vec<CFRetained<CFString>> = languages.iter().map(|l| CFString::from_str(l)).collect();
    let list = CFArray::from_retained_objects(&tags);
    let opaque: &CFArray = (*list).as_ref();
    // SAFETY: a live CTFont and a CFArray of CFStrings, the element type
    // the function documents for its language list; the array it returns
    // is owned by the `CFRetained`.
    let cascade = unsafe { ct.default_cascade_list_for_languages(Some(opaque)) }?;
    let cf: &CFType = &cascade;
    let object: &AnyObject = cf.as_ref();
    object.downcast_ref::<NSArray>().map(Message::retain)
}

// ── Timers, layers and the drag pasteboard (the motion and events passes) ──

/// A repeating NSTimer calling `tick` every `interval` seconds, added to the
/// current (main) run loop in its common modes, so it fires in the default
/// mode the probe pumps and in the event-tracking mode a button's or a drag's
/// mouse tracking runs; the caller invalidates it.
pub(super) fn common_modes_timer(
    _mtm: MainThreadMarker,
    interval: f64,
    tick: impl Fn() + 'static,
) -> Retained<objc2_foundation::NSTimer> {
    let block = block2::RcBlock::new(move |_timer: NonNull<objc2_foundation::NSTimer>| tick());
    // SAFETY: the block is called only on the run loop the timer is added to
    // below, the main thread's (the MainThreadMarker proves this is it), so
    // it never runs on another thread although it is not `Send`; the timer
    // retains the block.
    let timer = unsafe {
        objc2_foundation::NSTimer::timerWithTimeInterval_repeats_block(interval, true, &block)
    };
    // SAFETY: a valid timer and Foundation's `NSRunLoopCommonModes` constant;
    // the run loop retains the timer until it is invalidated.
    unsafe {
        objc2_foundation::NSRunLoop::currentRunLoop()
            .addTimer_forMode(&timer, objc2_foundation::NSRunLoopCommonModes);
    }
    timer
}

/// The presentation layer tree under `view`'s layer, to `depth` levels and
/// at most `limit` layers: per layer its path (`0.1.2`), class, opacity,
/// bounds size and affine transform (`a b c d tx ty`), and whether its 3D
/// transform is affine; the model layer's where it has no presentation layer.
pub(super) fn presentation_tree(view: &NSView, depth: usize, limit: usize) -> Vec<String> {
    let mut rows = Vec::new();
    if let Some(layer) = view.layer() {
        walk_layer(&layer, "0", depth, limit, &mut rows);
    }
    rows
}

fn walk_layer(
    layer: &objc2_quartz_core::CALayer,
    path: &str,
    depth: usize,
    limit: usize,
    rows: &mut Vec<String>,
) {
    if rows.len() >= limit {
        return;
    }
    // SAFETY: a getter that only reads; the copy it returns is owned by the
    // `Retained` (nil where the layer was never committed).
    let shown = unsafe { layer.presentationLayer() };
    let read: &objc2_quartz_core::CALayer = shown.as_deref().unwrap_or(layer);
    let a = read.affineTransform();
    let t3 = read.transform();
    let size = read.bounds().size;
    let any: &AnyObject = layer;
    rows.push(format!(
        "{path} {} opacity {:.4} size {:.2}x{:.2} affine {:.4} {:.4} {:.4} {:.4} {:.2} {:.2} m33 {:.4} m34 {:.5} m43 {:.2}{}",
        any.class().name().to_string_lossy(),
        read.opacity(),
        size.width,
        size.height,
        a.a,
        a.b,
        a.c,
        a.d,
        a.tx,
        a.ty,
        t3.m33,
        t3.m34,
        t3.m43,
        if shown.is_some() { "" } else { " (model)" },
    ));
    if depth == 0 {
        return;
    }
    // SAFETY: a getter that only reads; the array it returns is a copy
    // owned by the `Retained`.
    let Some(subs) = (unsafe { layer.sublayers() }) else {
        return;
    };
    for (i, sub) in subs.iter().enumerate() {
        walk_layer(
            &sub,
            &format!("{path}.{i}"),
            depth.saturating_sub(1),
            limit,
            rows,
        );
    }
}

/// A layer filled with an animation of its background colour from `from` to
/// `to` over `duration` seconds (linear), paused at `at` seconds into it: the
/// layer's speed 0 and time offset `at`, the animation beginning a
/// microsecond into the layer's local time (an explicit begin time, which
/// Core Animation keeps) and filling both ways, so the layer shows the
/// animation's value at `at` (less a microsecond) for as long as it lives.
pub(super) fn paused_color_layer(
    frame: objc2_core_foundation::CGRect,
    from: &objc2_core_graphics::CGColor,
    to: &objc2_core_graphics::CGColor,
    duration: f64,
    at: f64,
) -> Retained<objc2_quartz_core::CALayer> {
    use objc2_quartz_core::CAMediaTiming;
    let layer = objc2_quartz_core::CALayer::new();
    layer.setFrame(frame);
    layer.setBackgroundColor(Some(to));
    layer.setSpeed(0.0);
    layer.setTimeOffset(at);
    let animation = objc2_quartz_core::CABasicAnimation::animationWithKeyPath(Some(
        &NSString::from_str("backgroundColor"),
    ));
    let from_cf: &CFType = from;
    let to_cf: &CFType = to;
    let from_object: &AnyObject = from_cf.as_ref();
    let to_object: &AnyObject = to_cf.as_ref();
    // SAFETY: a `backgroundColor` animation's values are CGColors
    // (CAAnimation.h's fromValue/toValue are ids: a CGColorRef is a CF
    // object); the animation retains them.
    unsafe {
        animation.setFromValue(Some(from_object));
        animation.setToValue(Some(to_object));
    }
    animation.setDuration(duration);
    animation.setBeginTime(1e-6);
    // SAFETY: reads QuartzCore's `extern` constants.
    let (linear, both) = unsafe {
        (
            objc2_quartz_core::kCAMediaTimingFunctionLinear,
            objc2_quartz_core::kCAFillModeBoth,
        )
    };
    animation.setTimingFunction(Some(
        &objc2_quartz_core::CAMediaTimingFunction::functionWithName(linear),
    ));
    animation.setFillMode(both);
    animation.setRemovedOnCompletion(false);
    layer.addAnimation_forKey(&animation, Some(&NSString::from_str("probe")));
    layer
}

/// The drag pasteboard's change count (`NSPasteboardNameDrag`), which a
/// drag session that starts writes to.
pub(super) fn drag_pasteboard_change_count() -> NSInteger {
    // SAFETY: reads AppKit's `extern` NSString constant.
    let name = unsafe { objc2_app_kit::NSPasteboardNameDrag };
    objc2_app_kit::NSPasteboard::pasteboardWithName(name).changeCount()
}

/// `NSPasteboardTypeString`.
pub(super) fn string_pasteboard_type() -> &'static NSString {
    // SAFETY: reads AppKit's `extern` NSString constant.
    unsafe { objc2_app_kit::NSPasteboardTypeString }
}

/// Point `control`'s action at `-[NSApplication updateWindows]`, a method
/// that only redraws windows that need it: radio buttons sharing an action
/// form one group, and a spring-loaded button needs an action to perform.
pub(super) fn set_harmless_action(
    control: &objc2_app_kit::NSControl,
    app: &objc2_app_kit::NSApplication,
) {
    let target: &AnyObject = app;
    // SAFETY: the target is the application object, which outlives every
    // control; `updateWindows` takes no argument (the sender AppKit passes is
    // an extra register argument the method never reads) and returns void.
    unsafe {
        control.setTarget(Some(target));
        control.setAction(Some(sel!(updateWindows)));
    }
}

/// What the drop table hands its table and what it saw.
pub(super) struct DropRows {
    rows: Vec<Retained<NSView>>,
    /// How often AppKit asked the table to validate a drop.
    pub(super) validated: std::cell::Cell<u32>,
    /// The last proposed row and drop operation (0 on, 1 above).
    pub(super) last: std::cell::Cell<(NSInteger, usize)>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and `DropTable`
    // does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeDropTable"]
    #[ivars = DropRows]
    pub(super) struct DropTable;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for DropTable {}

    // SAFETY: every method of the protocol is optional; none is implemented.
    unsafe impl NSControlTextEditingDelegate for DropTable {}

    // SAFETY: each method's selector, argument and return types are
    // NSTableViewDataSource's (objc2-app-kit's `NSTableViewDataSource`).
    unsafe impl NSTableViewDataSource for DropTable {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn number_of_rows(&self, _table: &NSTableView) -> NSInteger {
            NSInteger::try_from(self.ivars().rows.len()).unwrap_or(NSInteger::MAX)
        }

        #[unsafe(method(tableView:validateDrop:proposedRow:proposedDropOperation:))]
        fn validate_drop(
            &self,
            _table: &NSTableView,
            _info: &objc2::runtime::ProtocolObject<dyn objc2_app_kit::NSDraggingInfo>,
            row: NSInteger,
            operation: objc2_app_kit::NSTableViewDropOperation,
        ) -> objc2_app_kit::NSDragOperation {
            let ivars = self.ivars();
            ivars.validated.set(ivars.validated.get().saturating_add(1));
            ivars.last.set((row, operation.0));
            objc2_app_kit::NSDragOperation::Copy
        }

        #[unsafe(method(tableView:acceptDrop:row:dropOperation:))]
        fn accept_drop(
            &self,
            _table: &NSTableView,
            _info: &objc2::runtime::ProtocolObject<dyn objc2_app_kit::NSDraggingInfo>,
            _row: NSInteger,
            _operation: objc2_app_kit::NSTableViewDropOperation,
        ) -> bool {
            false
        }
    }

    // SAFETY: the method's selector, argument and return types are
    // NSTableViewDelegate's (objc2-app-kit's `NSTableViewDelegate`).
    unsafe impl NSTableViewDelegate for DropTable {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn view_for(
            &self,
            _table: &NSTableView,
            _column: Option<&NSTableColumn>,
            row: NSInteger,
        ) -> Option<Retained<NSView>> {
            self.ivars().row_view(row)
        }
    }
);

impl DropRows {
    /// The view of `row`, `None` outside the table.
    fn row_view(&self, row: NSInteger) -> Option<Retained<NSView>> {
        let row = usize::try_from(row).ok()?;
        self.rows.get(row).cloned()
    }
}

impl DropTable {
    /// A one-column table's data source and delegate that hands out `rows`
    /// and accepts a copy dropped on or between them (validating, then
    /// refusing the drop itself, so nothing changes).
    pub(super) fn new(mtm: MainThreadMarker, rows: Vec<Retained<NSView>>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(DropRows {
            rows,
            validated: std::cell::Cell::new(0),
            last: std::cell::Cell::new((-1, 0)),
        });
        // SAFETY: NSObject's `init` on an allocated instance whose ivars are
        // set, as objc2's `define_class!` documents.
        unsafe { msg_send![super(this), init] }
    }
}

/// Make `source` the data source and delegate of `table`, or, with `None`,
/// clear both.
pub(super) fn set_drop_table(table: &NSTableView, source: Option<&DropTable>) {
    let data_source = source.map(objc2::runtime::ProtocolObject::from_ref);
    let delegate = source.map(objc2::runtime::ProtocolObject::from_ref);
    // SAFETY: both properties are weak; the caller keeps `source` alive
    // while the table can call it and clears both before dropping it.
    unsafe {
        table.setDataSource(data_source);
        table.setDelegate(delegate);
    }
}

/// `-[NSWindow addChildWindow:ordered:]` with `NSWindowAbove`: `child`
/// ordered in front of `parent` and moved with it.
pub(super) fn add_child_window(parent: &NSWindow, child: &NSWindow) {
    // SAFETY: the caller keeps both windows alive and takes `child` off
    // `parent` (removeChildWindow:) before it closes either.
    unsafe { parent.addChildWindow_ordered(child, objc2_app_kit::NSWindowOrderingMode::Above) };
}

thread_local! {
    /// The character index of each link a link label was clicked on, in
    /// order.
    static LINK_CLICKS: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

define_class!(
    // SAFETY: NSTextField has no subclassing requirements; `LinkLabel` has
    // no ivars and does not implement `Drop`, so NSTextField's inherited
    // initializers (labelWithString:'s) need no override.
    #[unsafe(super(NSTextField, objc2_app_kit::NSControl, NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NativeThemeOsProbeLinkLabel"]
    pub(super) struct LinkLabel;

    // SAFETY: NSObjectProtocol has no requirements beyond NSObject's.
    unsafe impl NSObjectProtocol for LinkLabel {}

    impl LinkLabel {
        // A text field is the delegate of the field editor that edits it,
        // and NSTextView's clickedOnLink:atIndex: asks its delegate first,
        // following the link (NSWorkspace) only where the delegate answers
        // NO: the click is recorded and the link not followed.
        // SAFETY: the selector, argument and return types are
        // NSTextViewDelegate's textView:clickedOnLink:atIndex:
        // (objc2-app-kit's `NSTextViewDelegate`).
        #[unsafe(method(textView:clickedOnLink:atIndex:))]
        fn clicked_on_link(
            &self,
            _view: &objc2_app_kit::NSTextView,
            _link: &AnyObject,
            index: objc2_foundation::NSUInteger,
        ) -> bool {
            LINK_CLICKS.with(|clicks| clicks.borrow_mut().push(index));
            true
        }
    }
);

/// `+[NSTextField labelWithString:]` sent to the link label class: a label
/// whose links, clicked, are recorded ([`link_clicks`]) and never followed.
pub(super) fn link_label(text: &NSString, mtm: MainThreadMarker) -> Retained<NSTextField> {
    let _ = mtm;
    let class = <LinkLabel as objc2::ClassType>::class();
    // SAFETY: labelWithString: is NSTextField's class factory (NSTextField.h),
    // inherited by LinkLabel, which adds no ivars; it returns an instance of
    // the receiving class, made on the main thread `mtm` proves this is.
    let label: Retained<LinkLabel> = unsafe { msg_send![class, labelWithString: text] };
    Retained::into_super(label)
}

/// The character index of each link click a link label recorded so far.
pub(super) fn link_clicks() -> Vec<usize> {
    LINK_CLICKS.with(|clicks| clicks.borrow().clone())
}
