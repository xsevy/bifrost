#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "macos", test))]
mod profile_files;
#[cfg(not(target_os = "macos"))]
mod unsupported;

#[cfg(target_os = "macos")]
pub use macos::{
    MacosBrowserCatalog as PlatformBrowserCatalog, MacosProfileCatalog as PlatformProfileCatalog,
};
#[cfg(not(target_os = "macos"))]
pub use unsupported::{
    UnsupportedBrowserCatalog as PlatformBrowserCatalog,
    UnsupportedProfileCatalog as PlatformProfileCatalog,
};
