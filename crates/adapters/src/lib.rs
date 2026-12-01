mod config_file;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod profile_files;
#[cfg(not(target_os = "macos"))]
mod unsupported;

pub use config_file::TomlConfigStore;
#[cfg(target_os = "macos")]
pub use macos::{
    MacosBrowserCatalog as PlatformBrowserCatalog,
    MacosContainerCatalog as PlatformContainerCatalog,
    MacosProfileCatalog as PlatformProfileCatalog,
};
#[cfg(not(target_os = "macos"))]
pub use unsupported::{
    UnsupportedBrowserCatalog as PlatformBrowserCatalog,
    UnsupportedContainerCatalog as PlatformContainerCatalog,
    UnsupportedProfileCatalog as PlatformProfileCatalog,
};
