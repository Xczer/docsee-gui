export interface DashboardWidget {
	id: string;
	type:
		| "container-summary"
		| "resource-usage"
		| "recent-events"
		| "disk-usage"
		| "quick-actions"
		| "container-chart";
	title: string;
	visible: boolean;
	position: number;
	size: "small" | "medium" | "large";
}
