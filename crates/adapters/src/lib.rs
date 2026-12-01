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
    MacosBrowserCatalog as PlatformBrowserCatalog, MacosBrowserLauncher as PlatformBrowserLauncher,
    MacosContainerCatalog as PlatformContainerCatalog,
    MacosDefaultBrowserRegistry as PlatformDefaultBrowserRegistry,
    MacosLinkReceiver as PlatformLinkReceiver, MacosNotifier as PlatformNotifier,
    MacosProfileCatalog as PlatformProfileCatalog,
};
#[cfg(not(target_os = "macos"))]
pub use unsupported::{
    UnsupportedBrowserCatalog as PlatformBrowserCatalog,
    UnsupportedBrowserLauncher as PlatformBrowserLauncher,
    UnsupportedContainerCatalog as PlatformContainerCatalog,
    UnsupportedDefaultBrowserRegistry as PlatformDefaultBrowserRegistry,
    UnsupportedLinkReceiver as PlatformLinkReceiver, UnsupportedNotifier as PlatformNotifier,
    UnsupportedProfileCatalog as PlatformProfileCatalog,
};
