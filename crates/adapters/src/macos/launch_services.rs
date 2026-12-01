use std::path::Path;
use std::ptr;

use objc2_core_foundation::{CFArray, CFBundle, CFDictionary, CFRetained, CFString, CFType, CFURL};
#[allow(deprecated)]
use objc2_core_services::{
    LSCopyAllHandlersForURLScheme, LSCopyApplicationURLsForBundleIdentifier,
    LSCopyDefaultHandlerForURLScheme, LSSetDefaultHandlerForURLScheme,
};

#[allow(deprecated)]
pub fn handlers_for_scheme(scheme: &str) -> Vec<String> {
    unsafe { LSCopyAllHandlersForURLScheme(&CFString::from_str(scheme)) }
        .map(|handlers| strings(&handlers).collect())
        .unwrap_or_default()
}

#[allow(deprecated)]
pub fn default_handler(scheme: &str) -> Option<String> {
    unsafe { LSCopyDefaultHandlerForURLScheme(&CFString::from_str(scheme)) }
        .map(|id| id.to_string())
}

#[allow(deprecated)]
pub fn set_default_handler(scheme: &str, bundle_id: &str) -> Result<(), i32> {
    let status = unsafe {
        LSSetDefaultHandlerForURLScheme(&CFString::from_str(scheme), &CFString::from_str(bundle_id))
    };
    if status == 0 { Ok(()) } else { Err(status) }
}

#[allow(deprecated)]
pub fn application_bundle(bundle_id: &str) -> Option<CFRetained<CFBundle>> {
    let urls = unsafe {
        LSCopyApplicationURLsForBundleIdentifier(&CFString::from_str(bundle_id), ptr::null_mut())
    }?;
    unsafe { urls.cast_unchecked::<CFURL>() }
        .iter()
        .filter(|url| url.to_file_path().is_some_and(|path| is_installed(&path)))
        .find_map(|url| CFBundle::new(None, Some(&url)))
}

fn is_installed(app: &Path) -> bool {
    app.exists()
        && !app.starts_with("/Volumes")
        && !app.components().any(|part| part.as_os_str() == ".Trash")
}

pub fn info_string(bundle: &CFBundle, key: &str) -> Option<String> {
    let text = info_value(bundle, key)?
        .downcast::<CFString>()
        .ok()?
        .to_string();
    (!text.is_empty()).then_some(text)
}

pub fn bundle_file_stem(bundle: &CFBundle) -> Option<String> {
    let path = bundle.bundle_url()?.to_file_path()?;
    Some(path.file_stem()?.to_string_lossy().into_owned())
}

pub fn declares_document_type(bundle: &CFBundle, matches: impl Fn(&str) -> bool) -> bool {
    let Some(entries) = info_value(bundle, "CFBundleDocumentTypes")
        .and_then(|value| value.downcast::<CFArray>().ok())
    else {
        return false;
    };
    let keys = [
        "LSItemContentTypes",
        "CFBundleTypeExtensions",
        "CFBundleTypeMIMETypes",
    ]
    .map(CFString::from_str);
    items(&entries)
        .filter_map(|entry| entry.downcast::<CFDictionary>().ok())
        .any(|entry| {
            let entry = unsafe { entry.cast_unchecked::<CFString, CFType>() };
            keys.iter()
                .filter_map(|key| entry.get(key)?.downcast::<CFArray>().ok())
                .any(|values| strings(&values).any(|value| matches(&value)))
        })
}

fn info_value(bundle: &CFBundle, key: &str) -> Option<CFRetained<CFType>> {
    bundle.value_for_info_dictionary_key(Some(&CFString::from_str(key)))
}

fn items(array: &CFArray) -> impl Iterator<Item = CFRetained<CFType>> + '_ {
    unsafe { array.cast_unchecked::<CFType>() }.iter()
}

fn strings(array: &CFArray) -> impl Iterator<Item = String> + '_ {
    items(array)
        .filter_map(|item| item.downcast::<CFString>().ok())
        .map(|text| text.to_string())
}
