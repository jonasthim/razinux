use super::*;
use crate::settings::Assignment;
use std::collections::{BTreeMap, BTreeSet};
impl ProfileBundle {
    pub fn validate(&self) -> Result<(), WorkspaceError> {
        Workspace {
            profiles: vec![self.profile.clone()],
            macros: self.macros.clone(),
            rules: vec![],
            active_profile: Some(self.profile.id),
            fallback_profile: Some(self.profile.id),
            app_switching: false,
        }
        .validate()
    }
}
impl Workspace {
    pub fn export_profile(&self, id: uuid::Uuid) -> Result<ProfileBundle, WorkspaceError> {
        self.validate()?;
        let mut profile = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or(WorkspaceError::Missing)?
            .clone();
        for mouse in profile.imported_mice.values_mut() {
            mouse.target = None;
        }
        let ids: BTreeSet<_> = profile.macro_ids().collect();
        Ok(ProfileBundle {
            profile,
            macros: self
                .macros
                .iter()
                .filter(|m| ids.contains(&m.id))
                .cloned()
                .collect(),
        })
    }
    pub fn import_profile(
        &mut self,
        mut bundle: ProfileBundle,
        policy: ImportConflict,
    ) -> Result<uuid::Uuid, WorkspaceError> {
        self.validate()?;
        bundle.validate()?;
        for mouse in bundle.profile.imported_mice.values_mut() {
            mouse.target = None;
        }
        let mut next = self.clone();
        let collision = next.profiles.iter().position(|p| {
            validation::normalized(&p.name) == validation::normalized(&bundle.profile.name)
        });
        if collision.is_some() && policy == ImportConflict::Reject {
            return Err(WorkspaceError::Conflict);
        }
        let mut macro_ids = BTreeMap::new();
        for mut m in bundle.macros {
            let original = m.id;
            if next.macros.contains(&m) {
                macro_ids.insert(original, original);
                continue;
            }
            if next.macros.iter().any(|old| old.id == m.id) {
                m.id = uuid::Uuid::new_v4();
            }
            m.name = unique_name(&m.name, next.macros.iter().map(|v| v.name.as_str()))?;
            macro_ids.insert(original, m.id);
            next.macros.push(m);
        }
        for settings in bundle.profile.devices.values_mut() {
            edit::visit_assignments(settings, |a| {
                if let Assignment::Macro(id) = a {
                    *id = macro_ids[id];
                }
            });
        }
        for binding in bundle.profile.mouse_macros.values_mut().flatten() {
            binding.macro_id = macro_ids[&binding.macro_id];
        }
        for keyboard in bundle.profile.imported_keyboards.values_mut() {
            if let ImportedKeyboardProfile::BlackWidowV4 { assignments } = keyboard {
                for row in assignments {
                    if let SavedKeyboardAction::Macro { macro_id, .. } = &mut row.action {
                        *macro_id = macro_ids[macro_id];
                    }
                }
            }
        }
        if let Some(index) = collision.filter(|_| policy == ImportConflict::Replace) {
            bundle.profile.id = next.profiles[index].id;
            next.profiles[index] = bundle.profile.clone();
        } else {
            bundle.profile.name = unique_name(
                &bundle.profile.name,
                next.profiles.iter().map(|p| p.name.as_str()),
            )?;
            if next.profiles.iter().any(|p| p.id == bundle.profile.id) {
                bundle.profile.id = uuid::Uuid::new_v4();
            }
            if next.profiles.is_empty() {
                next.active_profile = Some(bundle.profile.id);
                next.fallback_profile = Some(bundle.profile.id);
            }
            next.profiles.push(bundle.profile.clone());
        }
        next.validate()?;
        *self = next;
        Ok(bundle.profile.id)
    }
}
pub(crate) fn unique_name<'a>(
    base: &str,
    names: impl Iterator<Item = &'a str>,
) -> Result<String, WorkspaceError> {
    let used: BTreeSet<_> = names.map(validation::normalized).collect();
    if !used.contains(&validation::normalized(base)) {
        return Ok(base.into());
    }
    for i in 2..=MAX_PROFILES.max(MAX_MACROS) + 1 {
        let suffix = format!(" ({i})");
        let prefix: String = base.chars().take(128 - suffix.chars().count()).collect();
        let name = format!("{}{suffix}", prefix.trim_end());
        if !used.contains(&validation::normalized(&name)) {
            return Ok(name);
        }
    }
    Err(WorkspaceError::Limit)
}
