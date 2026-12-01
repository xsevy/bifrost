mod app_dirs;
mod browser_catalog;
mod container_catalog;
mod default_browser;
mod launch_services;
mod launcher;
mod link_receiver;
mod notifier;
mod profile_catalog;

pub use browser_catalog::MacosBrowserCatalog;
pub use container_catalog::MacosContainerCatalog;
pub use default_browser::MacosDefaultBrowserRegistry;
pub use launcher::MacosBrowserLauncher;
pub use link_receiver::MacosLinkReceiver;
pub use notifier::MacosNotifier;
pub use profile_catalog::MacosProfileCatalog;

const OWN_BUNDLE_ID: &str = "dev.bifrost.Bifrost";
