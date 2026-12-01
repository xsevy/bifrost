use std::collections::BTreeMap;

use bifrost_core::Error;
use bifrost_core::domain::Browser;
use bifrost_core::ports::BrowserCatalog;

use super::launch_services::{
    application_bundle, bundle_file_stem, declares_document_type, handlers_for_scheme, info_string,
};

use super::OWN_BUNDLE_ID;

const EXCLUDED_IDS: &[&str] = &[OWN_BUNDLE_ID, "com.jnahian.junction"];

pub struct MacosBrowserCatalog;

impl BrowserCatalog for MacosBrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error> {
        let bundle_ids: BTreeMap<String, String> = ["http", "https"]
            .into_iter()
            .flat_map(handlers_for_scheme)
            .filter(|id| !is_excluded(id))
            .map(|id| (id.to_lowercase(), id))
            .collect();
        Ok(bundle_ids.into_values().filter_map(browser).collect())
    }
}

fn browser(id: String) -> Option<Browser> {
    let bundle = application_bundle(&id)?;
    if !declares_document_type(&bundle, is_html) {
        return None;
    }
    let name = info_string(&bundle, "CFBundleDisplayName")
        .or_else(|| info_string(&bundle, "CFBundleName"))
        .or_else(|| bundle_file_stem(&bundle))?;
    Some(Browser { id, name })
}

fn is_excluded(id: &str) -> bool {
    EXCLUDED_IDS
        .iter()
        .any(|excluded| excluded.eq_ignore_ascii_case(id))
}

fn is_html(document_type: &str) -> bool {
    ["public.html", "html", "htm", "text/html"]
        .iter()
        .any(|html| document_type.eq_ignore_ascii_case(html))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_name_of_installed_app() {
        let safari = browser("com.apple.Safari".into()).unwrap();

        assert_eq!(safari.id, "com.apple.Safari");
        assert_eq!(safari.name, "Safari");
    }

    #[test]
    fn excludes_browser_pickers_ignoring_case() {
        assert!(is_excluded("com.jnahian.Junction"));
        assert!(is_excluded("dev.bifrost.bifrost"));
        assert!(!is_excluded("com.apple.Safari"));
    }

    #[test]
    fn recognizes_html_by_content_type_or_extension() {
        assert!(is_html("public.html"));
        assert!(is_html("HTML"));
        assert!(is_html("htm"));
        assert!(is_html("text/html"));
        assert!(!is_html("public.xhtml"));
        assert!(!is_html("shtml"));
    }

    #[test]
    fn skips_unknown_bundle_id() {
        assert!(browser("invalid.bifrost.missing".into()).is_none());
    }

    #[test]
    fn lists_safari_as_http_handler() {
        let browsers = MacosBrowserCatalog.list().unwrap();

        assert!(browsers.iter().any(|b| b.id == "com.apple.Safari"));
    }
}
