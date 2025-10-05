import { handleTauriError } from "$lib/services/tauri-commands";
import { invoke } from "@tauri-apps/api/core";

export interface BackupSchedule {
	id: string;
	volumeName: string;
	outputDir: string;
	frequency: "daily" | "weekly" | "monthly";
	dayOfWeek?: number; // 0-6, 0 = Sunday
	hour: number; // 0-23
	maxBackups: number;
	enabled: boolean;
	lastRun?: number;
	nextRun?: number;
}

export interface BackupLogEntry {
	scheduleId: string;
	volumeName: string;
	timestamp: number;
	success: boolean;
	message: string;
	outputPath?: string;
}

const STORAGE_KEY = "docsee-backup-schedules";
const LOG_STORAGE_KEY = "docsee-backup-logs";

function generateId(): string {
	return `bk-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`;
}

function loadSchedules(): BackupSchedule[] {
	try {
		const raw = localStorage.getItem(STORAGE_KEY);
		if (!raw) return [];
		return JSON.parse(raw);
	} catch {
		return [];
	}
}

function saveSchedules(schedules: BackupSchedule[]) {
	try {
		localStorage.setItem(STORAGE_KEY, JSON.stringify(schedules));
	} catch {
		// ignore storage errors
	}
}

function loadLogs(): BackupLogEntry[] {
	try {
		const raw = localStorage.getItem(LOG_STORAGE_KEY);
		if (!raw) return [];
		return JSON.parse(raw);
	} catch {
		return [];
	}
}

function saveLogs(logs: BackupLogEntry[]) {
	try {
		// cap at 200 so localStorage doesn't blow up over time
		const trimmed = logs.slice(-200);
		localStorage.setItem(LOG_STORAGE_KEY, JSON.stringify(trimmed));
	} catch {
		// ignore
	}
}

function formatTimestamp(date: Date): string {
	const y = date.getFullYear();
	const mo = String(date.getMonth() + 1).padStart(2, "0");
	const d = String(date.getDate()).padStart(2, "0");
	const h = String(date.getHours()).padStart(2, "0");
	const mi = String(date.getMinutes()).padStart(2, "0");
	const s = String(date.getSeconds()).padStart(2, "0");
	return `${y}-${mo}-${d}-${h}${mi}${s}`;
}

class BackupSchedulerStore {
	private _schedules = $state<BackupSchedule[]>([]);
	private _logs = $state<BackupLogEntry[]>([]);
	private _isRunning = $state(false);
	private _executingIds = $state<Set<string>>(new Set());
	private _error = $state<string | null>(null);
	private _intervalId: ReturnType<typeof setInterval> | null = null;

	constructor() {
		this._schedules = loadSchedules();
		this._logs = loadLogs();
		// recompute nextRun since app may have been closed for days
		for (const schedule of this._schedules) {
			if (schedule.enabled) {
				schedule.nextRun = this.calculateNextRun(schedule);
			}
		}
		this.save();
	}

	get schedules(): BackupSchedule[] {
		return this._schedules;
	}

	get logs(): BackupLogEntry[] {
		return this._logs;
	}

	get isRunning(): boolean {
		return this._isRunning;
	}

	get error(): string | null {
		return this._error;
	}

	isExecuting(id: string): boolean {
		return this._executingIds.has(id);
	}

	getSchedule(id: string): BackupSchedule | undefined {
		return this._schedules.find((s) => s.id === id);
	}

	getLogsForSchedule(id: string): BackupLogEntry[] {
		return this._logs.filter((l) => l.scheduleId === id);
	}

	addSchedule(schedule: Omit<BackupSchedule, "id">): string {
		const id = generateId();
		const newSchedule: BackupSchedule = {
			...schedule,
			id,
			nextRun: undefined,
		};

		if (newSchedule.enabled) {
			newSchedule.nextRun = this.calculateNextRun(newSchedule);
		}

		this._schedules = [...this._schedules, newSchedule];
		this.save();
		return id;
	}

	removeSchedule(id: string): void {
		this._schedules = this._schedules.filter((s) => s.id !== id);
		this.save();
	}

	updateSchedule(id: string, updates: Partial<BackupSchedule>): void {
		this._schedules = this._schedules.map((s) => {
			if (s.id !== id) return s;
			const updated = { ...s, ...updates };
			if (updated.enabled) {
				updated.nextRun = this.calculateNextRun(updated);
			} else {
				updated.nextRun = undefined;
			}
			return updated;
		});
		this.save();
	}

	toggleSchedule(id: string): void {
		const schedule = this._schedules.find((s) => s.id === id);
		if (!schedule) return;
		this.updateSchedule(id, { enabled: !schedule.enabled });
	}

	/** polls every 60s for anything due */
	start(): void {
		if (this._isRunning) return;
		this._isRunning = true;

		this._intervalId = setInterval(() => {
			this.checkDueBackups();
		}, 60_000);

		// don't wait a full minute for the first check
		this.checkDueBackups();
	}

	stop(): void {
		this._isRunning = false;
		if (this._intervalId) {
			clearInterval(this._intervalId);
			this._intervalId = null;
		}
	}

	/** manual trigger, ignores schedule */
	async runBackupNow(scheduleId: string): Promise<void> {
		const schedule = this._schedules.find((s) => s.id === scheduleId);
		if (!schedule) {
			this._error = "Schedule not found";
			return;
		}
		await this.executeBackup(schedule);
	}

	private async checkDueBackups(): Promise<void> {
		const now = Date.now();
		for (const schedule of this._schedules) {
			if (!schedule.enabled) continue;
			if (!schedule.nextRun) continue;
			if (this._executingIds.has(schedule.id)) continue;

			if (now >= schedule.nextRun) {
				await this.executeBackup(schedule);
			}
		}
	}

	private async executeBackup(schedule: BackupSchedule): Promise<void> {
		const newExecuting = new Set(this._executingIds);
		newExecuting.add(schedule.id);
		this._executingIds = newExecuting;
		this._error = null;

		const now = new Date();
		const timestamp = formatTimestamp(now);
		const outputPath = `${schedule.outputDir}/${schedule.volumeName}-${timestamp}.tar.gz`;

		try {
			const result: string = await invoke("export_volume_cmd", {
				volumeName: schedule.volumeName,
				outputPath,
			});

			// Log success
			const logEntry: BackupLogEntry = {
				scheduleId: schedule.id,
				volumeName: schedule.volumeName,
				timestamp: Date.now(),
				success: true,
				message: result || `Backup completed: ${outputPath}`,
				outputPath,
			};
			this._logs = [...this._logs, logEntry];
			saveLogs(this._logs);

			// updateSchedule also recomputes nextRun
			this.updateSchedule(schedule.id, {
				lastRun: Date.now(),
			});

			await this.cleanupOldBackups(schedule);
		} catch (err: any) {
			const msg = handleTauriError(err);
			this._error = msg;

			const logEntry: BackupLogEntry = {
				scheduleId: schedule.id,
				volumeName: schedule.volumeName,
				timestamp: Date.now(),
				success: false,
				message: `Backup failed: ${msg}`,
			};
			this._logs = [...this._logs, logEntry];
			saveLogs(this._logs);

			// still bump nextRun even on failure, warna infinite retry loop
			this.updateSchedule(schedule.id, {
				lastRun: Date.now(),
			});
		} finally {
			const updated = new Set(this._executingIds);
			updated.delete(schedule.id);
			this._executingIds = updated;
		}
	}

	private async cleanupOldBackups(schedule: BackupSchedule): Promise<void> {
		if (schedule.maxBackups <= 0) return;

		// can't actually delete files from here (no fs access), so we just
		// log which old backups the user can clean up manually
		const successfulBackups = this._logs
			.filter((l) => l.scheduleId === schedule.id && l.success && l.outputPath)
			.sort((a, b) => b.timestamp - a.timestamp);

		if (successfulBackups.length > schedule.maxBackups) {
			const excess = successfulBackups.slice(schedule.maxBackups);
			const logEntry: BackupLogEntry = {
				scheduleId: schedule.id,
				volumeName: schedule.volumeName,
				timestamp: Date.now(),
				success: true,
				message: `Retention limit reached (${schedule.maxBackups}). ${excess.length} older backup(s) may be eligible for manual cleanup: ${excess.map((e) => e.outputPath).join(", ")}`,
			};
			this._logs = [...this._logs, logEntry];
			saveLogs(this._logs);
		}
	}

	private calculateNextRun(schedule: BackupSchedule): number {
		const now = new Date();
		const next = new Date();

		next.setHours(schedule.hour, 0, 0, 0);

		switch (schedule.frequency) {
			case "daily":
				// time already gone today -> push to tomorrow
				if (next.getTime() <= now.getTime()) {
					next.setDate(next.getDate() + 1);
				}
				break;

			case "weekly": {
				const targetDay = schedule.dayOfWeek ?? 0;
				const currentDay = next.getDay();
				let daysUntil = targetDay - currentDay;
				if (daysUntil < 0) daysUntil += 7;
				// today is the day but hour passed, so next week
				if (daysUntil === 0 && next.getTime() <= now.getTime()) {
					daysUntil = 7;
				}
				next.setDate(next.getDate() + daysUntil);
				break;
			}

			case "monthly":
				if (next.getTime() <= now.getTime()) {
					next.setMonth(next.getMonth() + 1);
				}
				next.setDate(1);
				break;
		}

		return next.getTime();
	}

	private save(): void {
		saveSchedules(this._schedules);
	}
}

export const backupSchedulerStore = new BackupSchedulerStore();
