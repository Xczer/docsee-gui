import type { DashboardWidget } from "../types/dashboard";

const STORAGE_KEY = "docsee-dashboard-widgets";

const DEFAULT_WIDGETS: DashboardWidget[] = [
	{
		id: "container-summary",
		type: "container-summary",
		title: "Container Summary",
		visible: true,
		position: 0,
		size: "medium",
	},
	{
		id: "container-chart",
		type: "container-chart",
		title: "Container Status",
		visible: true,
		position: 1,
		size: "small",
	},
	{
		id: "resource-usage",
		type: "resource-usage",
		title: "Resource Usage",
		visible: true,
		position: 2,
		size: "medium",
	},
	{
		id: "quick-actions",
		type: "quick-actions",
		title: "Quick Actions",
		visible: true,
		position: 3,
		size: "medium",
	},
	{
		id: "recent-events",
		type: "recent-events",
		title: "Recent Events",
		visible: true,
		position: 4,
		size: "large",
	},
	{
		id: "disk-usage",
		type: "disk-usage",
		title: "Disk Usage",
		visible: true,
		position: 5,
		size: "small",
	},
];

class DashboardStore {
	private _widgets = $state<DashboardWidget[]>([]);

	constructor() {
		if (typeof window !== "undefined") {
			const stored = localStorage.getItem(STORAGE_KEY);
			if (stored) {
				try {
					const parsed = JSON.parse(stored) as DashboardWidget[];
					// keep saved layout but add any widget types that got added later
					const storedIds = new Set(parsed.map((w) => w.id));
					const merged = [
						...parsed,
						...DEFAULT_WIDGETS.filter((w) => !storedIds.has(w.id)).map((w) => ({
							...w,
							position: parsed.length + w.position,
						})),
					];
					this._widgets = merged;
				} catch {
					this._widgets = structuredClone(DEFAULT_WIDGETS);
				}
			} else {
				this._widgets = structuredClone(DEFAULT_WIDGETS);
			}
		} else {
			this._widgets = structuredClone(DEFAULT_WIDGETS);
		}
	}

	get widgets(): DashboardWidget[] {
		return this._widgets;
	}

	get visibleWidgets(): DashboardWidget[] {
		return this._widgets
			.filter((w) => w.visible)
			.sort((a, b) => a.position - b.position);
	}

	toggleWidget(id: string): void {
		const widget = this._widgets.find((w) => w.id === id);
		if (widget) {
			widget.visible = !widget.visible;
			this.save();
		}
	}

	resizeWidget(id: string, size: "small" | "medium" | "large"): void {
		const widget = this._widgets.find((w) => w.id === id);
		if (widget) {
			widget.size = size;
			this.save();
		}
	}

	reorderWidget(id: string, newPosition: number): void {
		const widget = this._widgets.find((w) => w.id === id);
		if (!widget) return;

		const oldPosition = widget.position;
		if (oldPosition === newPosition) return;

		for (const w of this._widgets) {
			if (w.id === id) {
				w.position = newPosition;
			} else if (oldPosition < newPosition) {
				// moving down, pull the ones in between up by one
				if (w.position > oldPosition && w.position <= newPosition) {
					w.position--;
				}
			} else {
				// moving up, push the ones in between down by one
				if (w.position >= newPosition && w.position < oldPosition) {
					w.position++;
				}
			}
		}
		this.save();
	}

	moveUp(id: string): void {
		const sorted = this._widgets
			.slice()
			.sort((a, b) => a.position - b.position);
		const idx = sorted.findIndex((w) => w.id === id);
		if (idx > 0) {
			const currentPos = sorted[idx].position;
			const prevPos = sorted[idx - 1].position;
			sorted[idx].position = prevPos;
			sorted[idx - 1].position = currentPos;
			this.save();
		}
	}

	moveDown(id: string): void {
		const sorted = this._widgets
			.slice()
			.sort((a, b) => a.position - b.position);
		const idx = sorted.findIndex((w) => w.id === id);
		if (idx < sorted.length - 1) {
			const currentPos = sorted[idx].position;
			const nextPos = sorted[idx + 1].position;
			sorted[idx].position = nextPos;
			sorted[idx + 1].position = currentPos;
			this.save();
		}
	}

	resetToDefaults(): void {
		this._widgets = structuredClone(DEFAULT_WIDGETS);
		this.save();
	}

	private save(): void {
		if (typeof window !== "undefined") {
			localStorage.setItem(STORAGE_KEY, JSON.stringify(this._widgets));
		}
	}
}

export const dashboardStore = new DashboardStore();
