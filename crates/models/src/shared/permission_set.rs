use std::str::FromStr;

use itertools::Itertools;
use serde::{Deserialize, Serialize};

use super::enums::UserPermission;

pub trait AssociatedPermission {
	fn associated(&self) -> Vec<UserPermission>;
}

/// A wrapper around a Vec<UserPermission> used for including any associated permissions
/// from the underlying permissions
#[derive(Debug, Serialize, Deserialize)]
pub struct PermissionSet(Vec<UserPermission>);

impl PermissionSet {
	pub fn new(permissions: Vec<UserPermission>) -> PermissionSet {
		PermissionSet(permissions)
	}

	/// Returns true iff the target permission would be effectively granted to a user
	/// holding this set — directly granted, or reachable transitively via associations.
	pub fn contains(&self, target: UserPermission) -> bool {
		permissions_satisfy(&self.0, target)
	}

	/// Returns a new PermissionSet with the target permission added to the explicit
	/// grants (no-op if it's already an explicit grant; a transitively-reachable
	/// permission is still added as an explicit grant when requested).
	pub fn with(mut self, target: UserPermission) -> PermissionSet {
		if !self.0.contains(&target) {
			self.0.push(target);
		}
		self
	}

	/// Returns a new PermissionSet with the target permission stripped from the
	/// explicit grants (no-op if absent). Does NOT strip transitive grants — if the
	/// set holds an upstream permission whose associations include the target, the
	/// target is still reachable via `contains` after this call. To revoke a
	/// transitively-granted permission, remove the upstream grant instead.
	pub fn without(mut self, target: UserPermission) -> PermissionSet {
		self.0.retain(|p| *p != target);
		self
	}

	/// Unwrap the underlying Vec<UserPermission> and include any associated permissions,
	/// recursively, so that callers see the transitive closure of granted permissions.
	pub fn resolve_into_vec(self) -> Vec<UserPermission> {
		let mut resolved: Vec<UserPermission> = Vec::new();
		let mut queue: Vec<UserPermission> = self.0;
		while let Some(permission) = queue.pop() {
			if !resolved.contains(&permission) {
				resolved.push(permission);
				queue.extend(permission.associated());
			}
		}
		resolved
	}

	pub fn resolve_into_string(self) -> Option<String> {
		let resolved = self.resolve_into_vec();
		if resolved.is_empty() {
			None
		} else {
			Some(resolved.into_iter().join(","))
		}
	}
}

impl From<String> for PermissionSet {
	fn from(s: String) -> PermissionSet {
		if s.is_empty() {
			return PermissionSet(vec![]);
		}
		let permissions = s
			.split(',')
			.map(str::trim)
			.filter(|s| !s.is_empty())
			.map(UserPermission::from_str)
			.filter_map(Result::ok)
			.collect();
		PermissionSet(permissions)
	}
}

impl AssociatedPermission for UserPermission {
	fn associated(&self) -> Vec<UserPermission> {
		match self {
			UserPermission::CreateBookClub => vec![UserPermission::AccessBookClub],
			UserPermission::EmailerRead => vec![UserPermission::EmailSend],
			UserPermission::EmailerCreate => vec![UserPermission::EmailerRead],
			UserPermission::EmailerManage => {
				vec![UserPermission::EmailerCreate, UserPermission::EmailerRead]
			},
			UserPermission::EmailArbitrarySend => vec![UserPermission::EmailSend],
			UserPermission::CreateLibrary => {
				vec![UserPermission::EditLibrary, UserPermission::ScanLibrary]
			},
			UserPermission::ManageLibrary => vec![
				UserPermission::ScanLibrary,
				UserPermission::EditLibrary,
				UserPermission::ManageLibrary,
				UserPermission::EditThumbnails,
			],
			UserPermission::DeleteLibrary => {
				vec![UserPermission::ManageLibrary]
			},
			UserPermission::CreateNotifier => vec![UserPermission::ReadNotifier],
			UserPermission::ManageNotifier => vec![
				UserPermission::DeleteNotifier,
				UserPermission::ReadNotifier,
				UserPermission::CreateNotifier,
			],
			UserPermission::DeleteNotifier => {
				vec![UserPermission::ManageNotifier, UserPermission::ReadNotifier]
			},
			UserPermission::CreateUser => vec![UserPermission::ReadUsers],
			UserPermission::LockUser => vec![UserPermission::ReadUsers],
			UserPermission::DeleteUser => {
				vec![UserPermission::UpdateUser, UserPermission::ReadUsers]
			},
			UserPermission::ManageUserSessions => vec![UserPermission::ReadUsers],
			UserPermission::ManageUsers => vec![
				UserPermission::DeleteUser,
				UserPermission::CreateUser,
				UserPermission::LockUser,
			],
			UserPermission::ReadBackgroundJobs => {
				vec![UserPermission::ReadEvents]
				// ^ it would feel a little weird to be able to see jobs but not their events
			},
			UserPermission::ManageBackgroundJobs => {
				vec![UserPermission::ReadBackgroundJobs]
			},
			UserPermission::ManageScheduledBackgroundJobs => {
				vec![UserPermission::ReadScheduledBackgroundJobs]
			},
			UserPermission::ReadPersistedLogs => {
				vec![UserPermission::ReadBackgroundJobs]
			},
			UserPermission::WriteBackMetadata => vec![UserPermission::EditMetadata],
			UserPermission::EditThumbnails => vec![],
			UserPermission::ViewAllSmartLists => vec![],
			UserPermission::MetadataFetchRecordManage => {
				vec![UserPermission::MetadataFetchRecordRead]
			},
			UserPermission::MetadataProviderManage => {
				vec![UserPermission::MetadataProviderRead]
			},
			UserPermission::ManageBookClubs => vec![UserPermission::ModerateBookClubs],
			UserPermission::ManageServer => vec![
				UserPermission::AccessGraphQLPlayground,
				UserPermission::CreateBookClub,
				UserPermission::EmailerManage,
				UserPermission::CreateLibrary,
				UserPermission::ManageLibrary,
				UserPermission::CreateNotifier,
				UserPermission::ManageNotifier,
				UserPermission::CreateUser,
				UserPermission::LockUser,
				UserPermission::ManageUsers,
				UserPermission::ReadPersistedLogs,
				UserPermission::WriteBackMetadata,
				UserPermission::EditThumbnails,
				UserPermission::ViewAllSmartLists,
				UserPermission::AccessApiKeys,
				UserPermission::ChangePassword,
				UserPermission::ChangeUsername,
				UserPermission::ChangeAvatar,
				UserPermission::EmailArbitrarySend,
				UserPermission::FileExplorer,
				UserPermission::UploadFile,
				UserPermission::DownloadFile,
				UserPermission::DeleteLibrary,
				UserPermission::ManageUserSessions,
				UserPermission::ManageBackgroundJobs,
				UserPermission::ManageScheduledBackgroundJobs,
				UserPermission::MetadataFetchRecordManage,
				UserPermission::MetadataProviderManage,
				UserPermission::ReadSystemLogs,
				UserPermission::ManageBookClubs,
				// TODO(permissions): the following are per-user feature-access perms,
				// included so that admins retain parity with the legacy is_server_owner
				// short-circuit. Likely candidates for removal once admins are issued
				// a separate "default user perms" bundle alongside ManageServer.
				// ^ the awkward part will be future features too, or if we did omit these from
				// manage server how would the "owner" user get them? do we let them grant themselves?
				// this needs a little more thought maybe
				UserPermission::AccessKoreaderSync,
				UserPermission::AccessKoboSync,
				UserPermission::AccessSmartList,
			],
			_ => vec![],
		}
	}
}

/// Determine whether a set of granted permissions satisfies a target permission, either
/// directly or via association.
pub fn permissions_satisfy(granted: &[UserPermission], target: UserPermission) -> bool {
	let mut pending = granted.to_vec();
	let mut checked = Vec::new();

	while let Some(permission) = pending.pop() {
		if permission == target {
			return true;
		}
		if !checked.contains(&permission) {
			checked.push(permission);
			pending.extend(permission.associated());
		}
	}

	false
}

/// Determine whether a set of granted permissions satisfies every required permission.
pub fn permissions_satisfy_all(
	granted: &[UserPermission],
	required: &[UserPermission],
) -> bool {
	required
		.iter()
		.all(|target| permissions_satisfy(granted, *target))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_contains_resolves_associated_permissions() {
		let set = PermissionSet::new(vec![UserPermission::ManageUsers]);
		assert!(set.contains(UserPermission::ManageUsers));
		assert!(set.contains(UserPermission::CreateUser));
		assert!(set.contains(UserPermission::LockUser));
		assert!(set.contains(UserPermission::UpdateUser));
		assert!(permissions_satisfy(
			&[UserPermission::ManageUsers],
			UserPermission::UpdateUser
		));
		assert!(!set.contains(UserPermission::AccessKoboSync));
	}

	#[test]
	fn test_with_adds_and_is_idempotent_on_explicit_grant() {
		let set = PermissionSet::new(vec![UserPermission::AccessApiKeys]);
		let extended = set.with(UserPermission::ManageServer);
		assert!(extended.contains(UserPermission::ManageServer));
		assert!(extended.contains(UserPermission::AccessApiKeys));

		// Idempotent: adding an already-present explicit grant does not duplicate it.
		let extended_again = extended.with(UserPermission::ManageServer);
		assert!(extended_again.contains(UserPermission::ManageServer));
	}

	#[test]
	fn test_without_strips_explicit_grant_only() {
		let set = PermissionSet::new(vec![
			UserPermission::ManageUsers,
			UserPermission::AccessApiKeys,
		]);
		let pruned = set.without(UserPermission::ManageUsers);
		assert!(!pruned.contains(UserPermission::ManageUsers));
		// CreateUser was reachable transitively via ManageUsers; with ManageUsers
		// stripped, it's no longer reachable.
		assert!(!pruned.contains(UserPermission::CreateUser));
		assert!(pruned.contains(UserPermission::AccessApiKeys));
	}
}
