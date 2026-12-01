mod list_browser_profiles;
mod list_browsers;

pub use list_browser_profiles::ListBrowserProfiles;
pub use list_browsers::ListBrowsers;

use crate::Error;

fn sort_by_name<T>(items: &mut [T], name: impl Fn(&T) -> &str) {
    items.sort_by_cached_key(|item| name(item).to_lowercase());
}

fn sorted_or_error<T>(
    listed: Result<Vec<T>, Error>,
    name: impl Fn(&T) -> &str,
) -> (Vec<T>, Option<Error>) {
    match listed {
        Ok(mut items) => {
            sort_by_name(&mut items, name);
            (items, None)
        }
        Err(error) => (vec![], Some(error)),
    }
}
