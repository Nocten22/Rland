use raw_window_handle::RawWindowHandle;

#[derive(Clone, Copy)]
pub struct NativeWindow {
    #[cfg(target_os = "macos")]
    ns_window: *mut std::ffi::c_void,
    #[cfg(target_os = "windows")]
    hwnd: isize,
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    _unused: (),
}

impl NativeWindow {
    pub fn from_raw(handle: RawWindowHandle) -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            if let RawWindowHandle::AppKit(appkit) = handle {
                use objc2::msg_send;
                use objc2::runtime::AnyObject;
                unsafe {
                    let ns_view = appkit.ns_view.as_ptr() as *mut AnyObject;
                    let ns_win: *mut AnyObject = msg_send![ns_view, window];
                    if !ns_win.is_null() {
                        return Some(Self {
                            ns_window: ns_win as *mut std::ffi::c_void,
                        });
                    }
                }
            }
            None
        }

        #[cfg(target_os = "windows")]
        {
            if let RawWindowHandle::Win32(win32) = handle {
                return Some(Self {
                    hwnd: win32.hwnd.get(),
                });
            }
            None
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let _ = handle;
            Some(Self { _unused: () })
        }
    }

    #[cfg(target_os = "macos")]
    pub fn init_overlay(&self) {
        use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
        use objc2::{msg_send, sel};
        use objc2_app_kit::{
            NSApplication, NSApplicationActivationPolicy, NSColor, NSWindow,
            NSWindowCollectionBehavior, NSWindowStyleMask,
        };
        use objc2_foundation::MainThreadMarker;
        use std::ffi::{c_char, c_void};
        use std::sync::Once;

        static REGISTER_PANEL: Once = Once::new();
        static mut PANEL_CLASS: *const AnyClass = std::ptr::null();

        unsafe extern "C" {
            fn object_setClass(obj: *mut AnyObject, cls: *const AnyClass) -> *const AnyClass;
            fn objc_allocateClassPair(
                superclass: *const AnyClass,
                name: *const c_char,
                extra_bytes: usize,
            ) -> *mut AnyClass;
            fn class_addMethod(
                cls: *mut AnyClass,
                name: Sel,
                imp: *const c_void,
                types: *const c_char,
            ) -> Bool;
            fn objc_registerClassPair(cls: *mut AnyClass);
        }

        unsafe extern "C" fn ret_yes(_this: *mut AnyObject, _cmd: Sel) -> Bool {
            Bool::YES
        }
        unsafe extern "C" fn ret_no(_this: *mut AnyObject, _cmd: Sel) -> Bool {
            Bool::NO
        }

        unsafe {
            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApplication::sharedApplication(mtm);
                app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            }

            REGISTER_PANEL.call_once(|| {
                if let Some(superclass) = AnyClass::get(c"NSPanel") {
                    let cls = objc_allocateClassPair(
                        superclass as *const AnyClass,
                        c"RustIslandPanel".as_ptr(),
                        0,
                    );
                    if !cls.is_null() {
                        let sig = c"B@:".as_ptr();
                        class_addMethod(cls, sel!(canBecomeKeyWindow), ret_yes as *const c_void, sig);
                        class_addMethod(cls, sel!(canBecomeMainWindow), ret_no as *const c_void, sig);
                        class_addMethod(cls, sel!(isFloatingPanel), ret_yes as *const c_void, sig);
                        objc_registerClassPair(cls);
                        PANEL_CLASS = cls as *const AnyClass;
                    }
                }
            });

            let win_obj = self.ns_window as *mut AnyObject;
            let ns_win = &*(self.ns_window as *const NSWindow);

            // Convert NSWindow into our NSPanel subclass so macOS allows it over Fullscreen Spaces
            if !PANEL_CLASS.is_null() {
                let _: () = msg_send![win_obj, orderOut: std::ptr::null::<AnyObject>()];
                object_setClass(win_obj, PANEL_CLASS);
            }

            // Enable NonactivatingPanel + Borderless so it floats over Fullscreen Spaces without stealing focus
            let cur_mask = ns_win.styleMask();
            ns_win.setStyleMask(cur_mask | NSWindowStyleMask::NonactivatingPanel);
            let _: () = msg_send![win_obj, setFloatingPanel: Bool::YES];
            let _: () = msg_send![win_obj, setWorksWhenModal: Bool::YES];
            let _: () = msg_send![win_obj, setBecomesKeyOnlyIfNeeded: Bool::YES];

            // Level 101 (NSPopUpMenuWindowLevel) floats cleanly above Fullscreen Spaces & sliding menu bar
            ns_win.setLevel(101);
            ns_win.setHidesOnDeactivate(false);
            ns_win.setOpaque(false);
            ns_win.setHasShadow(false);
            ns_win.setBackgroundColor(Some(&NSColor::clearColor()));
            ns_win.setAcceptsMouseMovedEvents(true);

            let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle;
            ns_win.setCollectionBehavior(behavior);

            ns_win.orderFrontRegardless();
        }
    }

    #[cfg(target_os = "windows")]
    pub fn init_overlay(&self) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetWindowLongW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            WS_EX_TOPMOST,
        };
        unsafe {
            let hwnd = self.hwnd as windows_sys::Win32::Foundation::HWND;
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
            SetWindowLongW(
                hwnd,
                GWL_EXSTYLE,
                ex | WS_EX_TOPMOST as i32 | WS_EX_TOOLWINDOW as i32 | WS_EX_NOACTIVATE as i32,
            );
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn init_overlay(&self) {}

    /// Positions and resizes the overlay window at top-center of the active screen.
    #[cfg(target_os = "macos")]
    pub fn set_top_center_frame(&self, logical_w: f64, logical_h: f64, flush_top: bool) {
        use objc2_app_kit::{NSScreen, NSWindow};
        use objc2_core_foundation::{CGPoint, CGRect, CGSize};
        use objc2_foundation::MainThreadMarker;

        unsafe {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let ns_win = &*(self.ns_window as *const NSWindow);
            let screen = ns_win
                .screen()
                .or_else(|| NSScreen::mainScreen(mtm));
            let Some(screen) = screen else {
                return;
            };

            let sframe = screen.frame();
            let top_margin = if flush_top { 0.0 } else { 4.0 };
            let x = sframe.origin.x + ((sframe.size.width - logical_w) * 0.5).round();
            // Cocoa origin is bottom-left, so top of screen is origin.y + size.height
            let y = sframe.origin.y + sframe.size.height - logical_h - top_margin;

            let rect = CGRect::new(CGPoint::new(x, y), CGSize::new(logical_w, logical_h));
            ns_win.setFrame_display(rect, true);
        }
    }

    #[cfg(target_os = "windows")]
    pub fn set_top_center_frame(&self, logical_w: f64, logical_h: f64, flush_top: bool) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SetWindowPos, HWND_TOPMOST, SM_CXSCREEN, SWP_NOACTIVATE,
        };
        unsafe {
            let hwnd = self.hwnd as windows_sys::Win32::Foundation::HWND;
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let w = logical_w.round() as i32;
            let h = logical_h.round() as i32;
            let x = (screen_w - w) / 2;
            let y = if flush_top { 0 } else { 8 };
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn set_top_center_frame(&self, _logical_w: f64, _logical_h: f64, _flush_top: bool) {}

    /// Zero-click global cursor hover detection (works even when app is inactive or another app is Fullscreen).
    #[cfg(target_os = "macos")]
    pub fn is_cursor_hovering(&self, is_auto_hidden: bool, was_hovered: bool) -> bool {
        use objc2_app_kit::{NSEvent, NSWindow};

        unsafe {
            let ns_win = &*(self.ns_window as *const NSWindow);
            let frame = ns_win.frame();
            let mouse = NSEvent::mouseLocation();

            let (pad_x, pad_top, pad_bottom) = if is_auto_hidden {
                // Generous top-center trigger zone when auto-hidden at the top edge
                (36.0, 6.0, 22.0)
            } else if was_hovered {
                (8.0, 8.0, 8.0)
            } else {
                (0.0, 2.0, 0.0)
            };

            let min_x = frame.origin.x - pad_x;
            let max_x = frame.origin.x + frame.size.width + pad_x;
            // Cocoa Y increases upward: top edge is origin.y + height, bottom edge is origin.y
            let min_y = frame.origin.y - pad_bottom;
            let max_y = frame.origin.y + frame.size.height + pad_top;

            mouse.x >= min_x && mouse.x <= max_x && mouse.y >= min_y && mouse.y <= max_y
        }
    }

    #[cfg(target_os = "windows")]
    pub fn is_cursor_hovering(&self, is_auto_hidden: bool, was_hovered: bool) -> bool {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};
        unsafe {
            let hwnd = self.hwnd as windows_sys::Win32::Foundation::HWND;
            let mut pt = POINT { x: 0, y: 0 };
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetCursorPos(&mut pt) != 0 && GetWindowRect(hwnd, &mut rc) != 0 {
                let (pad_x, pad_y) = if is_auto_hidden {
                    (36, 22)
                } else if was_hovered {
                    (8, 8)
                } else {
                    (0, 0)
                };
                return pt.x >= rc.left - pad_x
                    && pt.x <= rc.right + pad_x
                    && pt.y >= rc.top - 4
                    && pt.y <= rc.bottom + pad_y;
            }
            false
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn is_cursor_hovering(&self, _is_auto_hidden: bool, _was_hovered: bool) -> bool {
        false
    }

    #[cfg(target_os = "macos")]
    pub fn order_front(&self) {
        use objc2_app_kit::NSWindow;
        unsafe {
            let ns_win = &*(self.ns_window as *const NSWindow);
            ns_win.setLevel(101);
            ns_win.orderFrontRegardless();
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn order_front(&self) {}

    #[cfg(target_os = "macos")]
    pub fn set_visible(&self, visible: bool) {
        use objc2::msg_send;
        use objc2::runtime::AnyObject;
        use objc2_app_kit::NSWindow;
        unsafe {
            let ns_win = &*(self.ns_window as *const NSWindow);
            if visible {
                ns_win.setLevel(101);
                ns_win.orderFrontRegardless();
            } else {
                let win_obj = self.ns_window as *mut AnyObject;
                let _: () = msg_send![win_obj, orderOut: std::ptr::null::<AnyObject>()];
            }
        }
    }

    #[cfg(target_os = "windows")]
    pub fn set_visible(&self, visible: bool) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE};
        unsafe {
            let hwnd = self.hwnd as windows_sys::Win32::Foundation::HWND;
            ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn set_visible(&self, _visible: bool) {}
}
