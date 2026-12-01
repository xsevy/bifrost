use bifrost_core::domain::Profile;

#[derive(Default)]
struct Section {
    name: Option<String>,
    path: Option<String>,
}

impl Section {
    fn into_profile(self) -> Option<Profile> {
        let id = self.path.filter(|path| !path.is_empty())?;
        let name = self
            .name
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| id.clone());
        Some(Profile { id, name })
    }
}

pub fn profiles_ini_profiles(ini: &str) -> Result<Vec<Profile>, String> {
    let mut profiles = vec![];
    let mut section: Option<Section> = None;
    for line in ini.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            profiles.extend(section.take().and_then(Section::into_profile));
            section = is_profile_section(header).then(Section::default);
        } else if let (Some(section), Some((key, value))) = (&mut section, line.split_once('=')) {
            let value = Some(value.trim().to_string());
            match key.trim() {
                "Name" => section.name = value,
                "Path" => section.path = value,
                _ => {}
            }
        }
    }
    profiles.extend(section.and_then(Section::into_profile));
    Ok(profiles)
}

fn is_profile_section(header: &str) -> bool {
    header
        .strip_prefix("Profile")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_path_and_name_of_profile_sections_only() {
        let ini = "\
[Install6ED35B3CA1B5D3AF]
Default=Profiles/abc.default-release

[Profile1]
Name=Work
IsRelative=1
Path=Profiles/def.work

[Profile0]
Name=default
IsRelative=1
Path=Profiles/abc.default-release
Default=1

[General]
StartWithLastProfile=1
";

        let profiles = profiles_ini_profiles(ini).unwrap();

        assert_eq!(
            profiles,
            [
                Profile {
                    id: "Profiles/def.work".into(),
                    name: "Work".into()
                },
                Profile {
                    id: "Profiles/abc.default-release".into(),
                    name: "default".into()
                },
            ]
        );
    }

    #[test]
    fn skips_profile_without_path_and_names_unnamed_by_path() {
        let ini = "[Profile0]\nName=broken\n[Profile1]\nPath=/abs/p\n";

        let profiles = profiles_ini_profiles(ini).unwrap();

        assert_eq!(
            profiles,
            [Profile {
                id: "/abs/p".into(),
                name: "/abs/p".into()
            }]
        );
    }

    #[test]
    fn ignores_byte_order_mark_and_non_numbered_profile_sections() {
        let ini = "\u{feff}[Profile0]\nPath=a\n[ProfileGroups]\nPath=b\n";

        let profiles = profiles_ini_profiles(ini).unwrap();

        assert_eq!(
            profiles,
            [Profile {
                id: "a".into(),
                name: "a".into()
            }]
        );
    }
}
