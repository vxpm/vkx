//! Support for creating surfaces on a window through [`raw_window_handle`].

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

use crate::Extension;

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios"))))]
fn get_xlib() -> Option<&'static x11_dl::xlib::Xlib> {
    use std::sync::OnceLock;

    static XLIB: OnceLock<Option<x11_dl::xlib::Xlib>> = OnceLock::new();
    XLIB.get_or_init(|| x11_dl::xlib::Xlib::open().ok())
        .as_ref()
}

/// Window error.
#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Handle(#[from] raw_window_handle::HandleError),
    #[error("vulkan error {0:?}")]
    Vulkan(#[from] crate::ErrorCode),
    #[error("platform not supported by vkx")]
    NotSupported,
    #[error("handle was in an invalid state")]
    InvalidHandle,
    #[error("failed to load xlib dynamic library")]
    FailedToLoadXlib,
}

/// Get the required instance extensions for creating a surface using `display`.
pub fn get_required_extensions(
    display: impl HasDisplayHandle,
) -> Result<&'static [Extension], Error> {
    let handle = display.display_handle()?;
    let extensions = match handle.as_raw() {
        RawDisplayHandle::Windows(_) => &[Extension::KHR_Surface, Extension::KHR_Win32Surface],
        RawDisplayHandle::Wayland(_) => &[Extension::KHR_Surface, Extension::KHR_WaylandSurface],
        RawDisplayHandle::Xlib(_) => &[Extension::KHR_Surface, Extension::KHR_XlibSurface],
        RawDisplayHandle::Xcb(_) => &[Extension::KHR_Surface, Extension::KHR_XcbSurface],
        RawDisplayHandle::Android(_) => &[Extension::KHR_Surface, Extension::KHR_AndroidSurface],
        RawDisplayHandle::Ohos(_) => &[Extension::KHR_Surface, Extension::OHOS_Surface],
        RawDisplayHandle::AppKit(_) | RawDisplayHandle::UiKit(_) => {
            &[Extension::KHR_Surface, Extension::EXT_MetalSurface]
        }
        _ => return Err(Error::NotSupported),
    };

    Ok(extensions)
}

/// Creates a [`surface handle`](crate::SurfaceKHR) for the given `window` and `display` using
/// `instance`.
///
/// # Safety
/// The required extensions for this `display` must have been enabled in `instance`. To get a list
/// of them, use [`get_required_extensions`].
pub unsafe fn create_surface(
    instance: &crate::Instance,
    display: impl HasDisplayHandle,
    window: impl HasWindowHandle,
) -> Result<crate::SurfaceKHR, Error> {
    // https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#_wsi_surface

    let display = display.display_handle()?;
    let window = window.window_handle()?;

    let mut surface = Default::default();
    match (display.as_raw(), window.as_raw()) {
        (RawDisplayHandle::Wayland(display), RawWindowHandle::Wayland(window)) => {
            let info = crate::WaylandSurfaceCreateInfoKHR {
                display: display.display.as_ptr(),
                surface: window.surface.as_ptr(),
                ..Default::default()
            };

            unsafe { instance.create_wayland_surface_khr(&info, None, &mut surface)? }
        }

        (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(window)) => {
            let info = crate::XlibSurfaceCreateInfoKHR {
                dpy: display.display.ok_or(Error::InvalidHandle)?.as_ptr(),
                window: window.window,
                ..Default::default()
            };

            unsafe { instance.create_xlib_surface_khr(&info, None, &mut surface)? }
        }

        (RawDisplayHandle::Xcb(display), RawWindowHandle::Xcb(window)) => {
            let info = crate::XcbSurfaceCreateInfoKHR {
                connection: display.connection.ok_or(Error::InvalidHandle)?.as_ptr(),
                window: window.window.get(),
                ..Default::default()
            };

            unsafe { instance.create_xcb_surface_khr(&info, None, &mut surface)? }
        }

        (RawDisplayHandle::Android(_), RawWindowHandle::AndroidNdk(window)) => {
            let info = crate::AndroidSurfaceCreateInfoKHR {
                window: window.a_native_window.as_ptr(),
                ..Default::default()
            };

            unsafe { instance.create_android_surface_khr(&info, None, &mut surface)? }
        }

        (RawDisplayHandle::Windows(_), RawWindowHandle::Win32(window)) => {
            let info = crate::Win32SurfaceCreateInfoKHR {
                hwnd: window.hwnd.get(),
                hinstance: window.hinstance.ok_or(Error::InvalidHandle)?.get(),
                ..Default::default()
            };

            unsafe { instance.create_win_32_surface_khr(&info, None, &mut surface)? }
        }

        #[cfg(target_os = "macos")]
        (RawDisplayHandle::AppKit(_), RawWindowHandle::AppKit(window)) => {
            let layer = unsafe { raw_window_metal::Layer::from_ns_view(window.ns_view) };
            let info = crate::MetalSurfaceCreateInfoEXT {
                p_layer: layer.into_raw().as_ptr().cast(),
                ..Default::default()
            };

            unsafe { instance.create_metal_surface_ext(&info, None, &mut surface)? }
        }

        #[cfg(target_os = "ios")]
        (RawDisplayHandle::UiKit(_), RawWindowHandle::UiKit(window)) => {
            let layer = unsafe { raw_window_metal::Layer::from_ui_view(window.ui_view) };
            let info = crate::MetalSurfaceCreateInfoEXT {
                p_layer: layer.into_raw().as_ptr().cast(),
                ..Default::default()
            };

            unsafe { instance.create_metal_surface_ext(&info, None, &mut surface)? }
        }

        _ => return Err(Error::NotSupported),
    }

    Ok(surface)
}

/// Returns whether a given queue family on a physical device supports presentation to the given
/// display.
///
/// # Safety
/// Same as all other Vulkan functions, plus `device` must be child of an `instance` created with
/// the appropriate extensions for the given `display` (see [`get_required_extensions`]).
pub unsafe fn queue_family_supports_presentation(
    device: &crate::PhysicalDevice,
    family_idx: u32,
    display: impl HasDisplayHandle,
) -> Result<bool, Error> {
    // https://docs.vulkan.org/spec/latest/chapters/VK_KHR_surface/wsi.html#_querying_for_wsi_support

    let display = display.display_handle()?;
    let supported = match display.as_raw() {
        RawDisplayHandle::Wayland(display) => unsafe {
            device
                .get_wayland_presentation_support_khr(family_idx, display.display.as_ptr())
                .into()
        },

        RawDisplayHandle::Xlib(display) => unsafe {
            let dpy = display.display.ok_or(Error::InvalidHandle)?.as_ptr();

            // NOTE: this is a bit hacky but i'm not very interested in x11 support right now, this
            // is mostly intended for renderdoc support (which doesnt support wayland. why)
            let visual_id = cfg_select! {
                all(unix, not(any(target_os = "macos", target_os = "ios"))) => {{
                    let xlib = get_xlib().ok_or(Error::FailedToLoadXlib)?;

                    let visual = (xlib.XDefaultVisual)(dpy.cast(), display.screen);
                    let visual_id = (xlib.XVisualIDFromVisual)(visual);

                    visual_id
                }}
                _ => 0,
            };

            device
                .get_xlib_presentation_support_khr(family_idx, dpy, visual_id as u32)
                .into()
        },

        RawDisplayHandle::Xcb(display) => unsafe {
            // TODO: this should support querying the default visual like xlib does
            let connection = display.connection.ok_or(Error::InvalidHandle)?.as_ptr();
            device
                .get_xcb_presentation_support_khr(family_idx, connection, 0)
                .into()
        },

        RawDisplayHandle::Android(_) => true,
        RawDisplayHandle::Windows(_) => unsafe {
            device
                .get_win_32_presentation_support_khr(family_idx)
                .into()
        },

        RawDisplayHandle::AppKit(_) => true,
        RawDisplayHandle::UiKit(_) => true,

        _ => return Err(Error::NotSupported),
    };

    Ok(supported)
}
