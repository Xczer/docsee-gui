// simple local RBAC, everything sits in localStorage. no backend user table

export type Role = "admin" | "operator" | "viewer";

export interface User {
	id: string;
	username: string;
	displayName: string;
	role: Role;
	createdAt: number;
	lastLogin?: number;
}

export interface RolePermissions {
	canStartStop: boolean;
	canCreate: boolean;
	canRemove: boolean;
	canExec: boolean;
	canViewLogs: boolean;
	canViewStats: boolean;
	canPullImages: boolean;
	canBuildImages: boolean;
	canRemoveImages: boolean;
	canPushImages: boolean;
	canPrune: boolean;
	canModifySettings: boolean;
	canManageUsers: boolean;
	canManageNetworks: boolean;
	canManageVolumes: boolean;
	canManageK8s: boolean;
	canManageSwarm: boolean;
}

const ALL_TRUE_PERMISSIONS: RolePermissions = {
	canStartStop: true,
	canCreate: true,
	canRemove: true,
	canExec: true,
	canViewLogs: true,
	canViewStats: true,
	canPullImages: true,
	canBuildImages: true,
	canRemoveImages: true,
	canPushImages: true,
	canPrune: true,
	canModifySettings: true,
	canManageUsers: true,
	canManageNetworks: true,
	canManageVolumes: true,
	canManageK8s: true,
	canManageSwarm: true,
};

export const ROLE_PERMISSIONS: Record<Role, RolePermissions> = {
	admin: { ...ALL_TRUE_PERMISSIONS },
	operator: {
		canStartStop: true,
		canCreate: true,
		canRemove: true,
		canExec: true,
		canViewLogs: true,
		canViewStats: true,
		canPullImages: true,
		canBuildImages: true,
		canRemoveImages: true,
		canPushImages: true,
		canPrune: false,
		canModifySettings: false,
		canManageUsers: false,
		canManageNetworks: true,
		canManageVolumes: true,
		canManageK8s: true,
		canManageSwarm: true,
	},
	viewer: {
		canStartStop: false,
		canCreate: false,
		canRemove: false,
		canExec: false,
		canViewLogs: true,
		canViewStats: true,
		canPullImages: false,
		canBuildImages: false,
		canRemoveImages: false,
		canPushImages: false,
		canPrune: false,
		canModifySettings: false,
		canManageUsers: false,
		canManageNetworks: false,
		canManageVolumes: false,
		canManageK8s: false,
		canManageSwarm: false,
	},
};

export const ROLE_LABELS: Record<Role, string> = {
	admin: "Administrator",
	operator: "Operator",
	viewer: "Viewer",
};

export const ROLE_DESCRIPTIONS: Record<Role, string> = {
	admin:
		"Full access to all features including user management and system prune",
	operator:
		"Can manage containers, images, networks, and volumes but cannot manage users or prune",
	viewer:
		"Read-only access — can view logs and stats but cannot modify anything",
};

const STORAGE_KEY_USERS = "docsee-auth-users";
const STORAGE_KEY_CURRENT = "docsee-auth-current";
const STORAGE_KEY_ENABLED = "docsee-auth-enabled";

function generateId(): string {
	return crypto.randomUUID
		? crypto.randomUUID()
		: `${Date.now()}-${Math.random().toString(36).slice(2, 11)}`;
}

class AuthStore {
	private _users = $state<User[]>([]);
	private _currentUser = $state<User | null>(null);
	private _isAuthEnabled = $state(false);

	constructor() {
		this.load();
	}

	get users(): User[] {
		return this._users;
	}

	get currentUser(): User | null {
		return this._currentUser;
	}

	get isAuthEnabled(): boolean {
		return this._isAuthEnabled;
	}

	get permissions(): RolePermissions {
		// auth off = open everything, so old setups keep working
		if (!this._isAuthEnabled) {
			return { ...ALL_TRUE_PERMISSIONS };
		}
		// logged out = nothing allowed
		if (!this._currentUser) {
			return {
				canStartStop: false,
				canCreate: false,
				canRemove: false,
				canExec: false,
				canViewLogs: false,
				canViewStats: false,
				canPullImages: false,
				canBuildImages: false,
				canRemoveImages: false,
				canPushImages: false,
				canPrune: false,
				canModifySettings: false,
				canManageUsers: false,
				canManageNetworks: false,
				canManageVolumes: false,
				canManageK8s: false,
				canManageSwarm: false,
			};
		}
		return { ...ROLE_PERMISSIONS[this._currentUser.role] };
	}

	get isLoggedIn(): boolean {
		return !this._isAuthEnabled || this._currentUser !== null;
	}

	get needsLogin(): boolean {
		return this._isAuthEnabled && this._currentUser === null;
	}

	enableAuth(): void {
		this._isAuthEnabled = true;
		// seed a default admin otherwise you lock yourself out
		if (this._users.length === 0) {
			this.addUser("admin", "Administrator", "admin");
		}
		this.save();
	}

	disableAuth(): void {
		this._isAuthEnabled = false;
		this._currentUser = null;
		this.save();
	}

	login(username: string): boolean {
		const user = this._users.find((u) => u.username === username);
		if (!user) return false;

		user.lastLogin = Date.now();
		this._currentUser = user;
		this.save();
		return true;
	}

	logout(): void {
		this._currentUser = null;
		this.saveCurrent();
	}

	addUser(username: string, displayName: string, role: Role): User {
		if (this._users.some((u) => u.username === username)) {
			throw new Error(`User "${username}" already exists`);
		}

		const user: User = {
			id: generateId(),
			username,
			displayName,
			role,
			createdAt: Date.now(),
		};

		this._users = [...this._users, user];
		this.save();
		return user;
	}

	removeUser(id: string): void {
		// don't let someone delete the account they're using
		if (this._currentUser?.id === id) {
			throw new Error("Cannot remove the currently logged-in user");
		}
		this._users = this._users.filter((u) => u.id !== id);
		this.save();
	}

	updateUserRole(id: string, role: Role): void {
		const user = this._users.find((u) => u.id === id);
		if (!user) return;
		user.role = role;
		this._users = [...this._users];
		// agar current user hi hai toh usko bhi update karo
		if (this._currentUser?.id === id) {
			this._currentUser = { ...user };
		}
		this.save();
	}

	updateUserDisplayName(id: string, displayName: string): void {
		const user = this._users.find((u) => u.id === id);
		if (!user) return;
		user.displayName = displayName;
		this._users = [...this._users];
		if (this._currentUser?.id === id) {
			this._currentUser = { ...user };
		}
		this.save();
	}

	hasPermission(permission: keyof RolePermissions): boolean {
		return this.permissions[permission];
	}

	private save(): void {
		try {
			localStorage.setItem(STORAGE_KEY_USERS, JSON.stringify(this._users));
			localStorage.setItem(
				STORAGE_KEY_ENABLED,
				JSON.stringify(this._isAuthEnabled),
			);
			this.saveCurrent();
		} catch (e) {
			console.error("Failed to save auth state:", e);
		}
	}

	private saveCurrent(): void {
		try {
			if (this._currentUser) {
				localStorage.setItem(
					STORAGE_KEY_CURRENT,
					JSON.stringify(this._currentUser),
				);
			} else {
				localStorage.removeItem(STORAGE_KEY_CURRENT);
			}
		} catch (e) {
			console.error("Failed to save current user:", e);
		}
	}

	private load(): void {
		try {
			const enabledRaw = localStorage.getItem(STORAGE_KEY_ENABLED);
			if (enabledRaw !== null) {
				this._isAuthEnabled = JSON.parse(enabledRaw);
			}

			const usersRaw = localStorage.getItem(STORAGE_KEY_USERS);
			if (usersRaw) {
				this._users = JSON.parse(usersRaw);
			}

			const currentRaw = localStorage.getItem(STORAGE_KEY_CURRENT);
			if (currentRaw && this._isAuthEnabled) {
				const saved: User = JSON.parse(currentRaw);
				// user might've been deleted since last session
				const exists = this._users.find((u) => u.id === saved.id);
				if (exists) {
					this._currentUser = exists;
				}
			}
		} catch (e) {
			console.error("Failed to load auth state:", e);
		}
	}
}

export const authStore = new AuthStore();
