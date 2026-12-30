//! The page of a game over its picture, in the web view that the system brings along. A click goes to the page, or through all
//! of it to the game.
//!
//! What is the same everywhere is in [`Overlay`], and what each system does in its own way in `system`.

use crate::{NoopUi, UiLayer, html::Source};
use std::path::PathBuf;
use winit::window::{Window, WindowAttributes};

/// What there is to show.
pub struct Paper {
    pub source: Source,
    /// What a browser has after the `?` of its address.
    pub query: String,
    /// Where the web view may keep its own things. They can go at any time.
    pub folder: PathBuf,
}

/// What the window needs, so that something can lie over it and be clear.
pub fn looks(looks: WindowAttributes) -> WindowAttributes {
    #[cfg(windows)]
    let looks = winit::platform::windows::WindowAttributesExtWindows::with_clip_children(looks, false);
    looks
}

/// Lays the page over a window. Without one the game goes on, and says why there is none.
pub fn lay_over(window: &Window, paper: Paper) -> Box<dyn UiLayer> {
    #[cfg(all(feature = "ui", any(windows, target_os = "macos")))]
    match overlay::Overlay::new(window, paper) {
        Ok(overlay) => return Box::new(overlay),
        Err(problem) => eprintln!("PROBLEM: {problem}. The game goes on without its menus"),
    }
    #[cfg(not(all(feature = "ui", any(windows, target_os = "macos"))))]
    {
        let _ = (window, paper);
        eprintln!(
            "This build shows no words and menus over the picture. Those for Windows and a Mac do, with the feature ui of \
             das_desktop, and so does a browser: cargo das play"
        );
    }
    Box::new(NoopUi)
}

#[cfg(all(feature = "ui", any(windows, target_os = "macos")))]
mod overlay {
    use super::{Paper, system};
    use crate::{Touch, UiLayer, clock, talk::Talk};
    use std::{borrow::Cow, cell::RefCell, rc::Rc, sync::Arc};
    use winit::window::Window;
    use wry::{
        NewWindowResponse, Rect, WebContext, WebView, WebViewBuilder,
        dpi::{PhysicalPosition, PhysicalSize},
        http::{Request, Response, header::CONTENT_TYPE},
    };

    /// The page has an address of its own, because without one it has no `?` and keeps nothing.
    const SCHEME: &str = "das";
    /// Seconds between two times that the page hears that the player does something, and that its file is looked at.
    const STIRS: f64 = 0.2;
    const LOOKS: f64 = 0.5;

    pub struct Overlay {
        // In this order they go: the page before what it lies in.
        view: WebView,
        place: system::Place,
        _context: WebContext,
        source: Arc<crate::html::Source>,
        talk: Rc<RefCell<Talk>>,
        stirred: f64,
        looked: f64,
        /// So that a page which is gone is not told about for every picture.
        failed: bool,
    }

    fn all_of(width: u32, height: u32) -> Rect {
        Rect { position: PhysicalPosition::new(0, 0).into(), size: PhysicalSize::new(width, height).into() }
    }

    impl Overlay {
        pub fn new(window: &Window, paper: Paper) -> Result<Self, String> {
            let place = system::Place::within(window)?;
            let mut context = WebContext::new(Some(paper.folder.join("web")));
            let (talk, source) = (Rc::new(RefCell::new(Talk::default())), Arc::new(paper.source));
            let (hears, reads) = (talk.clone(), source.clone());
            let answer = move |_: &str, request: Request<Vec<u8>>| {
                let is_page = request.uri().path() == "/";
                let (status, text) = if is_page { (200, reads.read()) } else { (404, String::new()) };
                let answer =
                    Response::builder().status(status).header(CONTENT_TYPE, "text/html; charset=utf-8");
                // It has nothing in it that could be wrong.
                answer.body(Cow::Owned(text.into_bytes())).unwrap_or_default()
            };
            let size = window.inner_size();
            let builder = WebViewBuilder::new_with_web_context(&mut context)
                .with_transparent(true)
                .with_bounds(all_of(size.width, size.height))
                .with_custom_protocol(SCHEME.to_owned(), answer)
                .with_ipc_handler(move |request| hears.borrow_mut().hear(request.body()))
                // A page of ours goes nowhere else, and opens nothing.
                .with_navigation_handler(|to| {
                    to.starts_with("das:") || to.starts_with("http://das.localhost/")
                })
                .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
                .with_hotkeys_zoom(false)
                .with_general_autofill_enabled(false)
                .with_devtools(cfg!(debug_assertions))
                .with_focused(false)
                .with_url(format!("{SCHEME}://localhost/?{}", paper.query));
            let view = place.show(system::settle(builder))?;
            Ok(Self {
                view,
                place,
                _context: context,
                source,
                talk,
                stirred: 0.0,
                looked: 0.0,
                failed: false,
            })
        }

        fn check(&mut self, done: wry::Result<()>) {
            if let Err(error) = done
                && !std::mem::replace(&mut self.failed, true)
            {
                let problem =
                    format!("the page over the picture stopped working ({error}). Start the game again");
                self.talk.borrow_mut().problems.push(problem);
            }
        }

        fn flush(&mut self) {
            // The view may answer at once, so nobody may still be reading.
            let script = self.talk.borrow_mut().script();
            if let Some(script) = script {
                let done = self.view.evaluate_script(&script);
                self.check(done);
            }
        }
    }

    impl UiLayer for Overlay {
        fn apply(&mut self, changes: &[(String, String)]) {
            self.talk.borrow_mut().tell(changes);
        }

        fn set_interactive(&mut self, on: bool) {
            self.talk.borrow_mut().go_through(!on);
            self.flush();
            let done = self.place.give_mouse(&self.view, on);
            self.check(done);
        }

        fn drain_commands(&mut self, commands: &mut Vec<String>) {
            commands.append(&mut self.talk.borrow_mut().commands);
        }

        fn keep_up(&mut self) {
            if clock() - self.looked > LOOKS {
                self.looked = clock();
                if self.source.is_stale() {
                    let done = self.view.reload();
                    self.check(done);
                }
            }
            self.flush();
        }

        fn drain_touches(&mut self, touches: &mut Vec<Touch>) {
            touches.append(&mut self.talk.borrow_mut().touches);
        }

        fn drain_problems(&mut self, problems: &mut Vec<String>) {
            problems.append(&mut self.talk.borrow_mut().problems);
        }

        fn stir(&mut self) {
            if clock() - self.stirred > STIRS {
                self.stirred = clock();
                self.talk.borrow_mut().stir();
            }
        }

        fn press(&mut self, key: &str) -> bool {
            self.talk.borrow_mut().pad(key);
            true
        }

        fn has_keys(&self) -> bool {
            self.place.has_keys()
        }

        fn resize(&mut self, width: u32, height: u32, _scale: f64) {
            // The view asks the system itself how large a point is.
            let done = self.view.set_bounds(all_of(width, height));
            self.check(done);
        }
    }
}

#[cfg(all(feature = "ui", windows))]
mod system {
    use windows::Win32::{
        Foundation::HWND,
        UI::{
            Input::KeyboardAndMouse::{EnableWindow, SetFocus},
            WindowsAndMessaging::GetForegroundWindow,
        },
    };
    use winit::{
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
        window::Window,
    };
    use wry::{WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

    /// The game's window. The page is a window of its own within it.
    pub struct Place(HWND);

    /// Keys like F5 and Ctrl+P belong to the game.
    pub fn settle(builder: WebViewBuilder<'_>) -> WebViewBuilder<'_> {
        builder.with_browser_accelerator_keys(false).with_default_context_menus(false)
    }

    impl Place {
        pub fn within(window: &Window) -> Result<Self, String> {
            match window.window_handle().map(|handle| handle.as_raw()) {
                Ok(RawWindowHandle::Win32(handle)) => Ok(Self(HWND(handle.hwnd.get() as *mut _))),
                _ => Err("the window has no handle for the page to be laid over".to_owned()),
            }
        }

        pub fn show(&self, builder: WebViewBuilder<'_>) -> Result<WebView, String> {
            let handle = winit::raw_window_handle::Win32WindowHandle::new(
                std::num::NonZeroIsize::new(self.0.0 as isize).ok_or("the window is gone")?,
            );
            // SAFETY: the window outlives the page, because `Shown` lets go of the page first.
            let window = unsafe { winit::raw_window_handle::WindowHandle::borrow_raw(handle.into()) };
            builder.build_as_child(&window).map_err(|error| {
                format!(
                    "the page cannot be shown over the picture ({error}). Install the WebView2 runtime from \
                     https://developer.microsoft.com/microsoft-edge/webview2"
                )
            })
        }

        /// Windows gives what happens over a window that is disabled to the one below it.
        pub fn give_mouse(&self, view: &WebView, on: bool) -> wry::Result<()> {
            // SAFETY: both windows are ours and there, and this is their thread.
            unsafe {
                if on {
                    _ = EnableWindow(view.hwnd(), true);
                    // Not while somebody works in another program.
                    if self.has_keys() { view.focus() } else { Ok(()) }
                } else {
                    if self.has_keys() {
                        // It returns who had the keys before, and an error if nobody did.
                        _ = SetFocus(Some(self.0));
                    }
                    _ = EnableWindow(view.hwnd(), false);
                    Ok(())
                }
            }
        }

        pub fn has_keys(&self) -> bool {
            // SAFETY: it only asks.
            unsafe { GetForegroundWindow() == self.0 }
        }
    }
}

#[cfg(all(feature = "ui", target_os = "macos"))]
mod system {
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
    use objc2_app_kit::{NSAutoresizingMaskOptions, NSView};
    use objc2_foundation::NSPoint;
    use std::{cell::Cell, ptr::NonNull};
    use winit::{
        raw_window_handle::{AppKitWindowHandle, HasWindowHandle, RawWindowHandle, WindowHandle},
        window::Window,
    };
    use wry::{WebView, WebViewBuilder};

    define_class!(
        // SAFETY: a view may be made into another kind of view, and this one has nothing to drop.
        #[unsafe(super(NSView))]
        #[thread_kind = MainThreadOnly]
        #[ivars = Cell<bool>]
        /// Holds the page. While it is told so, a click goes through it and everything in it.
        struct Pane;

        impl Pane {
            // SAFETY: AppKit asks it like this.
            #[unsafe(method_id(hitTest:))]
            fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
                if self.ivars().get() {
                    None
                } else {
                    // SAFETY: that is what a view does anyway.
                    unsafe { msg_send![super(self), hitTest: point] }
                }
            }
        }
    );

    /// The game's own view, and the pane with the page over it.
    pub struct Place {
        game: Retained<NSView>,
        pane: Retained<Pane>,
    }

    pub fn settle(builder: WebViewBuilder<'_>) -> WebViewBuilder<'_> {
        use wry::WebViewBuilderExtDarwin as _;
        builder.with_accept_first_mouse(true).with_allow_link_preview(false)
    }

    impl Place {
        pub fn within(window: &Window) -> Result<Self, String> {
            let thread = MainThreadMarker::new().ok_or("the page can only be shown by the main thread")?;
            let Ok(RawWindowHandle::AppKit(handle)) = window.window_handle().map(|handle| handle.as_raw())
            else {
                return Err("the window has no view for the page to be laid over".to_owned());
            };
            // SAFETY: the window is there, so its view is too, and this is the main thread.
            let game = unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) };
            let game = game.ok_or("the window has lost its view")?;
            let pane = Pane::alloc(thread).set_ivars(Cell::new(false));
            // SAFETY: that is how every view is made.
            let pane: Retained<Pane> = unsafe { msg_send![super(pane), initWithFrame: game.bounds()] };
            let grows =
                NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable;
            pane.setAutoresizingMask(grows);
            game.addSubview(&pane);
            Ok(Self { game, pane })
        }

        pub fn show(&self, builder: WebViewBuilder<'_>) -> Result<WebView, String> {
            let view = NonNull::from(&*self.pane).cast();
            // SAFETY: the pane outlives the page, because `Overlay` lets go of the page first.
            let window = unsafe { WindowHandle::borrow_raw(AppKitWindowHandle::new(view).into()) };
            builder.build_as_child(&window).map_err(|error| {
                format!("the page cannot be shown over the picture ({error}). It needs macOS 12 or newer")
            })
        }

        pub fn give_mouse(&self, view: &WebView, on: bool) -> wry::Result<()> {
            self.pane.ivars().set(!on);
            if on {
                return view.focus();
            }
            if let Some(window) = self.game.window() {
                window.makeFirstResponder(Some(&self.game));
            }
            Ok(())
        }

        pub fn has_keys(&self) -> bool {
            self.game.window().is_some_and(|window| window.isKeyWindow())
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            self.pane.removeFromSuperview();
        }
    }
}
