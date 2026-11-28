use std::sync::{Arc, Mutex, PoisonError};

use crate::ThemeAtlas;

/// The hand-off between the watcher thread and the UI thread (spec §10.2): the pending atlas and
/// the last rebuild error. A poisoned lock is taken as it is — the data is a plain `Option`.
#[derive(Default)]
pub(crate) struct Handoff {
    pending: Mutex<Option<ThemeAtlas>>,
    last_error: Mutex<Option<String>>,
}

impl Handoff {
    /// The step the watcher thread runs on each OS change: `rebuild`, store the atlas or the
    /// error, wake egui.
    pub(crate) fn on_change<E: std::fmt::Display>(
        &self,
        ctx: &egui::Context,
        rebuild: &dyn Fn() -> Result<ThemeAtlas, E>,
    ) {
        match rebuild() {
            Ok(atlas) => {
                *self.pending.lock().unwrap_or_else(PoisonError::into_inner) = Some(atlas);
                *self
                    .last_error
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = None;
                ctx.request_repaint();
            }
            Err(error) => {
                *self
                    .last_error
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(error.to_string());
                ctx.request_repaint();
            }
        }
    }

    pub(crate) fn take(&self) -> Option<ThemeAtlas> {
        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    pub(crate) fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Why [`ThemeWatcher::system_rebuild`] built no atlas.
#[derive(Debug)]
#[non_exhaustive]
pub enum RebuildError {
    /// The desktop's theme could not be read (`native_theme::next::Theme::from_system`).
    Theme(native_theme::next::Error),
    /// The theme states a value egui cannot draw ([`Unmapped`](crate::next::Unmapped)).
    Unmapped(crate::next::Unmapped),
}

impl std::fmt::Display for RebuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Theme(error) => error.fmt(f),
            Self::Unmapped(unmapped) => unmapped.fmt(f),
        }
    }
}

/// Transparent: the error shows as the one it holds, and its source is that error's own, so a
/// chain printed error by error names each cause once.
impl std::error::Error for RebuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Theme(error) => error.source(),
            Self::Unmapped(unmapped) => unmapped.source(),
        }
    }
}

impl From<native_theme::next::Error> for RebuildError {
    fn from(error: native_theme::next::Error) -> Self {
        Self::Theme(error)
    }
}

impl From<crate::next::Unmapped> for RebuildError {
    fn from(unmapped: crate::next::Unmapped) -> Self {
        Self::Unmapped(unmapped)
    }
}

/// Watch for OS theme changes, rebuild the atlas off the UI thread with the application's
/// `rebuild` closure, and wake egui with `ctx.request_repaint()` (spec §10.2). Installation stays
/// on the UI thread: [`ThemeWatcher::take`] is the hand-off.
#[must_use = "dropping the watcher stops it immediately"]
pub struct ThemeWatcher {
    handoff: Arc<Handoff>,
    _subscription: native_theme::watch::ThemeSubscription,
}

impl std::fmt::Debug for ThemeWatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let pending = self
            .handoff
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some();
        f.debug_struct("ThemeWatcher")
            .field("pending", &pending)
            .finish_non_exhaustive()
    }
}

impl ThemeWatcher {
    /// Start watching. `rebuild` runs on the watcher thread after each change event and
    /// returns the atlas to hand over: [`ThemeWatcher::system_rebuild`] for an application on
    /// the OS theme, else a closure that builds exactly what the application built at start-up,
    /// every builder input included, after `native_theme::detect::invalidate_caches()`
    /// (`native-theme/src/detect.rs:230`) when it reads the OS (spec §10.2).
    ///
    /// Bind the result: dropping it stops the watch and joins the thread
    /// (`native-theme/src/watch/mod.rs:201-222`). `Send` but not `Sync`, like native-theme's
    /// subscription (`native-theme/src/watch/mod.rs:109-111`).
    ///
    /// # Errors
    /// Propagates `native_theme::watch::on_theme_change` (`native-theme/src/watch/mod.rs:435`),
    /// which reports `Error::WatchUnavailable` on desktops and feature sets it cannot watch
    /// (`:435-492`) and `Error::ReaderFailed` when a backend could not start. A `rebuild` error
    /// is not returned here; it is kept for [`ThemeWatcher::last_error`], and egui is woken with
    /// `ctx.request_repaint()` either way, so the next pass reads the new atlas or the error.
    pub fn start<E: std::fmt::Display>(
        ctx: &egui::Context,
        rebuild: impl Fn() -> Result<ThemeAtlas, E> + Send + 'static,
    ) -> native_theme::Result<ThemeWatcher> {
        let handoff = Arc::new(Handoff::default());
        let worker = Arc::clone(&handoff);
        let ctx = ctx.clone();
        let subscription =
            native_theme::watch::on_theme_change(move |_event| worker.on_change(&ctx, &rebuild))?;
        Ok(Self {
            handoff,
            _subscription: subscription,
        })
    }

    /// The OS-theme rebuild: `native_theme::detect::invalidate_caches()`, then the desktop's
    /// theme read again (`native_theme::next::Theme::from_system`) and resolved in its own
    /// context for each scheme, for an active and an inactive window, built by
    /// [`ThemeAtlas::next_builder`] with the context's scheme as the OS colour mode and, where
    /// `system-fonts` is on, the OS's faces for the light theme's text
    /// ([`next::font_plan_from_system`](crate::next::font_plan_from_system)).
    ///
    /// `from_system` picks the running OS version's preset, so an application that pinned one
    /// with `Theme::from_system_with_preset(preset)` passes [`start`](Self::start) a closure
    /// that reads with it again: `invalidate_caches()`, then `from_system_with_preset(preset)`
    /// and [`ThemeAtlas::next_builder`]. An application with fonts or a
    /// [`NextBuilder::style_patch`](crate::NextBuilder::style_patch) of its own, which this
    /// rebuild drops, adds them to that builder in its closure.
    ///
    /// # Errors
    /// [`RebuildError::Theme`] with `native_theme::next::Theme::from_system`'s error, and
    /// [`RebuildError::Unmapped`] with [`NextBuilder::build`](crate::NextBuilder::build)'s
    /// and [`next::font_plan_from_system`](crate::next::font_plan_from_system)'s
    /// [`Unmapped`](crate::next::Unmapped).
    pub fn system_rebuild() -> Result<ThemeAtlas, RebuildError> {
        use native_theme::next::Scheme;
        native_theme::detect::invalidate_caches();
        let theme = native_theme::next::Theme::from_system()?;
        let os = theme.context();
        let [light, light_inactive, dark, dark_inactive] = [
            os.clone().with_scheme(Scheme::Light),
            os.clone()
                .with_scheme(Scheme::Light)
                .with_window_active(false),
            os.clone().with_scheme(Scheme::Dark),
            os.clone()
                .with_scheme(Scheme::Dark)
                .with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx));
        let builder = ThemeAtlas::next_builder(&light, &light_inactive, &dark, &dark_inactive)
            .os_mode(os.scheme);
        #[cfg(feature = "system-fonts")]
        let builder = builder.fonts(crate::next::font_plan_from_system(&light)?);
        Ok(builder.build()?)
    }

    /// Take the pending atlas, if the OS theme changed since the last call. Non-blocking, and
    /// `None` on the overwhelming majority of frames. Install the result; `install` flushes
    /// the icon cache and requests the repaint (spec §10.3), unless `rebuild` returned the atlas
    /// already installed, whose install restores the base styles alone
    /// ([`ThemeAtlas::install`]).
    #[must_use]
    pub fn take(&self) -> Option<ThemeAtlas> {
        self.handoff.take()
    }

    /// The most recent `rebuild`'s error, as text — a `String`, not an [`Error`](crate::Error), because
    /// `native_theme::error::Error` is not `Clone` (`native-theme/src/error.rs:60-62`); `None`
    /// again once a later `rebuild` succeeds. A failed `rebuild` requests a repaint, as a
    /// successful one does, so an idle application reads it on the next pass.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.handoff.last_error()
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use native_theme::error::Error;
    use native_theme::next::{Preset, Theme, ThemeContext};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// Adwaita's atlas on the 0.8.0 model (`next::to_theme`), and the rebuild that hands out
    /// a copy of it.
    fn adwaita() -> Result<
        (
            ThemeAtlas,
            impl Fn() -> native_theme::Result<ThemeAtlas> + Send + 'static,
        ),
        crate::next::Unmapped,
    > {
        let theme = Theme::preset(Preset::Adwaita);
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx));
        let atlas = crate::next::to_theme(&light, &light_inactive, &dark, &dark_inactive)?;
        let copy = atlas.clone();
        Ok((atlas, move || Ok(copy.clone())))
    }

    /// T15 (a): one change → one rebuild, one atlas handed over once, one repaint.
    #[test]
    fn a_rebuilt_atlas_is_handed_over_once_with_one_repaint() -> TestResult {
        let (_, adwaita) = adwaita()?;
        let ctx = egui::Context::default();
        let repaints = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&repaints);
        ctx.set_request_repaint_callback(move |_| {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        let rebuild = move || {
            counted.fetch_add(1, Ordering::SeqCst);
            adwaita()
        };
        let handoff = Handoff::default();
        handoff.on_change(&ctx, &rebuild);
        let expected = Theme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::light())
            .name;
        assert_eq!(
            handoff.take().map(|a| a.name().to_owned()),
            Some(expected.to_string())
        );
        assert!(handoff.take().is_none());
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert_eq!(repaints.load(Ordering::SeqCst), 1);
        assert!(ctx.has_requested_repaint());
        assert!(handoff.last_error().is_none());
        Ok(())
    }

    /// T15 (b): a failed rebuild publishes nothing and keeps its message until a later success;
    /// it wakes the UI with one repaint, as a success does (M7-35).
    #[test]
    fn a_failed_rebuild_hands_over_nothing_and_keeps_its_message() -> TestResult {
        let (_, adwaita) = adwaita()?;
        let ctx = egui::Context::default();
        let repaints = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&repaints);
        ctx.set_request_repaint_callback(move |_| {
            seen.fetch_add(1, Ordering::SeqCst);
        });
        let handoff = Handoff::default();
        let failing = || {
            Err(Error::WatchUnavailable {
                reason: "native-theme-egui test",
            })
        };
        handoff.on_change(&ctx, &failing);
        assert_eq!(
            repaints.load(Ordering::SeqCst),
            1,
            "the failure woke the UI"
        );
        assert!(ctx.has_requested_repaint());
        assert!(handoff.take().is_none());
        assert!(
            handoff
                .last_error()
                .is_some_and(|m| m.contains("native-theme-egui test"))
        );
        handoff.on_change(&ctx, &adwaita);
        assert!(handoff.take().is_some());
        assert!(handoff.last_error().is_none());
        Ok(())
    }

    /// T15 (c): `start` never panics, whatever the desktop (`native-theme/src/watch/mod.rs:435-492`):
    /// `Ok` or any error passes, and only a panic fails.
    #[test]
    fn start_never_panics_without_a_desktop() {
        let ctx = egui::Context::default();
        if let Err(e) = ThemeWatcher::start(&ctx, ThemeWatcher::system_rebuild) {
            println!("start returned an error: {e:?}");
        }
    }

    /// Point 23: each failure of `system_rebuild` keeps its own variant and its text, and is
    /// transparent: its source is the held error's own, so a chain printed error by error
    /// names no cause twice.
    #[test]
    fn a_rebuild_error_shows_and_sources_what_failed() {
        use std::error::Error as _;
        let chain = |e: &dyn std::error::Error| {
            let mut texts = vec![e.to_string()];
            let mut next = e.source();
            while let Some(cause) = next {
                texts.push(cause.to_string());
                next = cause.source();
            }
            texts
        };
        let io = || std::io::Error::other("native-theme-egui test");
        for theme in [
            native_theme::next::Error::WatchUnavailable {
                reason: "native-theme-egui test".to_owned(),
            },
            native_theme::next::Error::Io(io()),
        ] {
            let held = chain(&theme);
            let error = RebuildError::from(theme);
            assert!(matches!(error, RebuildError::Theme(_)));
            assert_eq!(chain(&error), held);
        }
        let error = RebuildError::from(native_theme::next::Error::Io(io()));
        assert_eq!(
            error.source().map(|s| s.to_string()),
            Some(io().to_string())
        );
        let unmapped = crate::next::Unmapped("button.fill");
        let error = RebuildError::from(unmapped);
        assert!(matches!(error, RebuildError::Unmapped(u) if u == unmapped));
        assert_eq!(chain(&error), vec![unmapped.to_string()]);
    }

    /// M7-05: an application struct that derives `Debug` can hold an `Option<ThemeWatcher>`,
    /// the README's own pattern; a running watcher shows whether an atlas is pending.
    #[test]
    fn a_struct_deriving_debug_can_hold_a_watcher() -> TestResult {
        let (_, adwaita) = adwaita()?;
        #[derive(Debug)]
        struct App {
            watcher: Option<ThemeWatcher>,
        }
        let ctx = egui::Context::default();
        let app = App {
            watcher: ThemeWatcher::start(&ctx, adwaita).ok(),
        };
        let shown = format!("{app:?}");
        match app.watcher {
            Some(_) => assert!(
                shown.contains("ThemeWatcher { pending: false, .. }")
                    || shown.contains("ThemeWatcher { pending: true, .. }"),
                "{shown}"
            ),
            None => assert_eq!(shown, "App { watcher: None }"),
        }
        Ok(())
    }
}
