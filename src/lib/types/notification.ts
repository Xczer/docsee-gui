export interface Notification {
	id: string;
	timestamp: number;
	title: string;
	message: string;
	severity: "info" | "success" | "warning" | "error";
	source: string;
	read: boolean;
	actionUrl?: string;
}
