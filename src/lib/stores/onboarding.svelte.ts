class OnboardingStore {
	private _hasCompleted = $state(false);

	constructor() {
		if (typeof window !== "undefined") {
			this._hasCompleted =
				localStorage.getItem("docsee-onboarding-complete") === "true";
		}
	}

	get hasCompleted() {
		return this._hasCompleted;
	}

	complete() {
		this._hasCompleted = true;
		localStorage.setItem("docsee-onboarding-complete", "true");
	}

	reset() {
		this._hasCompleted = false;
		localStorage.removeItem("docsee-onboarding-complete");
	}
}

export const onboardingStore = new OnboardingStore();
