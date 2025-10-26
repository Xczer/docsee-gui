import type { Notification } from "../types/notification";

const STORAGE_KEY = "docsee-notifications";
const MAX_NOTIFICATIONS = 200;

function loadFromStorage(): Notification[] {
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (raw) {
			const parsed = JSON.parse(raw);
			if (Array.isArray(parsed)) {
				return parsed;
			}
		}
	} catch {
		// corrupt json, just start fresh
	}
	return [];
}

function saveToStorage(notifications: Notification[]) {
	try {
		localStorage.setItem(STORAGE_KEY, JSON.stringify(notifications));
	} catch {
		// storage full or blocked, skip persisting
	}
}

class NotificationsStore {
	private _notifications = $state<Notification[]>(loadFromStorage());

	get notifications(): Notification[] {
		return this._notifications;
	}

	get unreadCount(): number {
		return this._notifications.filter((n) => !n.read).length;
	}

	get unreadNotifications(): Notification[] {
		return this._notifications.filter((n) => !n.read);
	}

	addNotification(
		title: string,
		message: string,
		severity: Notification["severity"],
		source: string,
		actionUrl?: string,
	) {
		const notification: Notification = {
			id: crypto.randomUUID(),
			timestamp: Date.now(),
			title,
			message,
			severity,
			source,
			read: false,
			actionUrl,
		};

		// newest on top, cap the list so storage doesnt blow up
		this._notifications = [notification, ...this._notifications].slice(
			0,
			MAX_NOTIFICATIONS,
		);

		saveToStorage(this._notifications);
	}

	markAsRead(id: string) {
		this._notifications = this._notifications.map((n) =>
			n.id === id ? { ...n, read: true } : n,
		);
		saveToStorage(this._notifications);
	}

	markAllAsRead() {
		this._notifications = this._notifications.map((n) => ({
			...n,
			read: true,
		}));
		saveToStorage(this._notifications);
	}

	removeNotification(id: string) {
		this._notifications = this._notifications.filter((n) => n.id !== id);
		saveToStorage(this._notifications);
	}

	clearAll() {
		this._notifications = [];
		saveToStorage(this._notifications);
	}
}

export const notificationsStore = new NotificationsStore();
