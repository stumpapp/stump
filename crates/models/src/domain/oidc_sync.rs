use std::collections::{BTreeSet, HashMap};

use crate::shared::{enums::UserPermission, permission_set::PermissionSet};

pub fn oidc_claims_to_permission_set(
	groups: &[String],
	mapping: &HashMap<String, Vec<UserPermission>>,
) -> PermissionSet {
	let new_permissions: Vec<UserPermission> = groups
		.iter()
		.flat_map(|g| mapping.get(g).into_iter().flatten().copied())
		.collect::<std::collections::HashSet<_>>() // deduplicate
		.into_iter()
		.collect();
	PermissionSet::new(new_permissions)
}

// TODO(nit): kinda doesn't belong _exclusively_ to oidc, but auth more generally
// i think until we have more domain fns in similar boat it can stay here

/// Returns the permissions to assign while creating a user. The first
/// user is an admin unless OIDC group mapping is configured, which
/// takes precedence
pub fn bootstrap_permissions(
	has_users: bool,
	mapping: Option<&HashMap<String, Vec<UserPermission>>>,
	groups: &[String],
) -> Option<String> {
	let mapping = mapping.filter(|mapping| !mapping.is_empty());
	let permissions = match mapping {
		Some(mapping) => {
			let permissions = oidc_claims_to_permission_set(groups, mapping);
			if !has_users && !permissions.contains(UserPermission::ManageServer) {
				tracing::warn!(
					"The first OIDC user does not receive ManageServer from the configured group mapping; grant it to an OIDC group or use the CLI to assign an administrator"
				);
			}
			permissions
		},
		None if !has_users => PermissionSet::new(vec![UserPermission::ManageServer]),
		None => PermissionSet::new(vec![]),
	};

	permissions.resolve_into_string()
}

/// Parses a csv of groups into a set
pub fn parse_oidc_groups(groups: &Option<String>) -> BTreeSet<String> {
	groups
		.as_deref()
		.unwrap_or_default()
		.split(',')
		.map(|group| group.trim().to_string())
		.filter(|group| !group.is_empty())
		.collect()
}

/// Returns the groups to reconcile library access against, or none if the effective sets did not change
pub fn oidc_groups_to_reconcile(
	existing: &Option<String>,
	updated: &Option<String>,
) -> Option<Vec<String>> {
	let updated = parse_oidc_groups(updated);
	if parse_oidc_groups(existing) == updated {
		return None;
	}
	Some(updated.into_iter().collect())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_oidc_claims_to_permission_set_deduplication() {
		let groups = vec![
			"group1".to_string(),
			"group2".to_string(),
			"group1".to_string(), // duplicate
		];

		let mut mapping = HashMap::new();
		mapping.insert("group1".to_string(), vec![UserPermission::ManageServer]);
		mapping.insert("group2".to_string(), vec![UserPermission::ManageUsers]);

		let permissions_set = oidc_claims_to_permission_set(&groups, &mapping);
		let resolved = permissions_set
			.resolve_into_string()
			.expect("Failed to resolve permissions");

		assert!(resolved.contains(UserPermission::ManageServer.to_string().as_str()));
		assert!(resolved.contains(UserPermission::ManageUsers.to_string().as_str()));
	}

	#[test]
	fn test_first_user_without_oidc_mapping_gets_server_admin() {
		let permissions = PermissionSet::from(
			bootstrap_permissions(false, None, &[])
				.expect("first user should get permissions"),
		);
		assert!(permissions.contains(UserPermission::ManageServer));
	}

	#[test]
	fn test_first_oidc_user_keeps_mapped_permissions() {
		let groups = vec!["readers".to_string()];
		let mapping =
			HashMap::from([("readers".to_string(), vec![UserPermission::ReadUsers])]);
		let permissions = PermissionSet::from(
			bootstrap_permissions(false, Some(&mapping), &groups)
				.expect("mapped permissions should be preserved"),
		);
		assert!(permissions.contains(UserPermission::ReadUsers));
		assert!(!permissions.contains(UserPermission::ManageServer));
		// ^ should only get what is mapped
	}

	#[test]
	fn test_oidc_claims_to_permission_set_no_mapping() {
		let groups = vec!["group1".to_string(), "group2".to_string()];

		let mapping = HashMap::new(); // empty mapping

		let permissions_set = oidc_claims_to_permission_set(&groups, &mapping);
		let resolved = permissions_set.resolve_into_string();

		assert!(resolved.is_none());
	}

	/// if no change then no reconcil needed
	#[test]
	fn test_unchanged_oidc_groups_do_not_trigger_reconciliation() {
		assert_eq!(
			oidc_groups_to_reconcile(
				&Some("readers, admins".to_string()),
				&Some("readers, admins".to_string())
			),
			None,
		);
	}

	// love a good long name
	/// if the string csv values are different but resolve to the same effective set of groups then
	/// no reconcile is needed
	#[test]
	fn test_reordered_or_otherwise_effectively_equivalent_oidc_groups_do_not_trigger_reconciliation()
	 {
		assert_eq!(
			oidc_groups_to_reconcile(
				&Some("readers, admins".to_string()),
				&Some("admins,readers,readers,".to_string())
			),
			None,
		);
		assert_eq!(oidc_groups_to_reconcile(&Some("".to_string()), &None), None);
	}

	/// if changed then yeah reconcile
	#[test]
	fn test_changed_oidc_groups_trigger_reconciliation() {
		assert_eq!(
			oidc_groups_to_reconcile(
				&Some("readers".to_string()),
				&Some("readers,admins".to_string())
			),
			Some(vec!["admins".to_string(), "readers".to_string()]),
		);
	}

	/// if changed to be empty then yeah reconcile, more of a sanity check
	#[test]
	fn test_clearing_oidc_groups_triggers_empty_group_reconciliation() {
		assert_eq!(
			oidc_groups_to_reconcile(&Some("readers".to_string()), &None),
			Some(vec![]),
		);
	}
}
