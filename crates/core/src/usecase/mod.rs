mod add_rule;
mod check_target;
#[cfg(test)]
mod fakes;
mod list_browser_profiles;
mod list_browsers;
mod match_url;
mod open_url;
mod register_as_default;
mod remove_rule;
mod set_default;
mod show_config;

pub use add_rule::AddRule;
pub use list_browser_profiles::ListBrowserProfiles;
pub use list_browsers::ListBrowsers;
pub use match_url::MatchUrl;
pub use open_url::OpenUrl;
pub use register_as_default::RegisterAsDefault;
pub use remove_rule::RemoveRule;
pub use set_default::SetDefault;
pub use show_config::ShowConfig;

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
