mod list_browser_profiles;
mod list_browsers;

pub use list_browser_profiles::ListBrowserProfiles;
pub use list_browsers::ListBrowsers;

fn sort_by_name<T>(items: &mut [T], name: impl Fn(&T) -> &str) {
    items.sort_by_cached_key(|item| name(item).to_lowercase());
}
