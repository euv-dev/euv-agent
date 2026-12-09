use super::*;

thread_local! {
    /// Active browser camera `MediaStream` and offscreen `<video>` capture handle.
    pub(crate) static WEB_CAMERA_HANDLE: RefCell<Option<WebLiveMediaHandle>> = const { RefCell::new(None) };
    /// Active browser screen-share `MediaStream` and offscreen `<video>` capture handle.
    pub(crate) static WEB_SCREEN_HANDLE: RefCell<Option<WebLiveMediaHandle>> = const { RefCell::new(None) };
}
