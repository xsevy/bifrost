use crate::Error;
use crate::domain::{ResolvedTarget, Target};
use crate::ports::{BrowserCatalog, ContainerCatalog, ProfileCatalog};

pub(super) fn check_target(
    browsers: &impl BrowserCatalog,
    profiles: &impl ProfileCatalog,
    containers: &impl ContainerCatalog,
    target: &Target,
) -> Result<ResolvedTarget, Error> {
    let browser = browsers
        .list()?
        .into_iter()
        .find(|b| b.id == target.browser)
        .ok_or_else(|| Error::UnknownBrowser(target.browser.clone()))?;
    let Some(profile_id) = &target.profile else {
        if target.container.is_some() {
            return Err(Error::ContainerWithoutProfile);
        }
        return Ok(ResolvedTarget {
            browser,
            profile: None,
        });
    };
    let profile = profiles
        .list(&browser)?
        .into_iter()
        .find(|p| &p.id == profile_id)
        .ok_or_else(|| Error::UnknownProfile {
            browser: browser.id.clone(),
            profile: profile_id.clone(),
        })?;
    let container = target
        .container
        .map(|id| {
            containers
                .list(&browser, &profile)?
                .into_iter()
                .find(|c| c.id == id)
                .ok_or_else(|| Error::UnknownContainer {
                    profile: profile.id.clone(),
                    container: id,
                })
        })
        .transpose()?;
    Ok(ResolvedTarget {
        browser,
        profile: Some((profile, container)),
    })
}
