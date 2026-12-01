use crate::Error;
use crate::domain::Target;
use crate::ports::{BrowserCatalog, ContainerCatalog, ProfileCatalog};

pub(super) fn check_target(
    browsers: &impl BrowserCatalog,
    profiles: &impl ProfileCatalog,
    containers: &impl ContainerCatalog,
    target: &Target,
) -> Result<(), Error> {
    let browser = browsers
        .list()?
        .into_iter()
        .find(|b| b.id == target.browser)
        .ok_or_else(|| Error::UnknownBrowser(target.browser.clone()))?;
    let Some(profile_id) = &target.profile else {
        return match target.container {
            Some(_) => Err(Error::ContainerWithoutProfile),
            None => Ok(()),
        };
    };
    let profile = profiles
        .list(&browser)?
        .into_iter()
        .find(|p| &p.id == profile_id)
        .ok_or_else(|| Error::UnknownProfile {
            browser: browser.id.clone(),
            profile: profile_id.clone(),
        })?;
    let Some(container) = target.container else {
        return Ok(());
    };
    if containers
        .list(&browser, &profile)?
        .iter()
        .any(|c| c.id == container)
    {
        Ok(())
    } else {
        Err(Error::UnknownContainer {
            profile: profile.id,
            container,
        })
    }
}
