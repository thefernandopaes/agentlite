import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";

interface AppConfig {
	provider: string;
	api_key: string;
	model: string;
	persona: string;
	hotkey: string;
	auto_start: boolean;
	auto_hide_seconds: number;
	stt_engine: string;
	tts_engine: string;
	tts_voice: string;
	tts_speed: number;
	tts_enabled: boolean;
	onboarding_complete: boolean;
	budget_weekly_usd: number;
	wake_word_enabled: boolean;
}

export type SttEngine = "auto" | "webspeech" | "whisper" | "openai_cloud";
export type TtsEngine = "webspeech" | "openai" | "kokoro" | "piper";

interface SettingsState {
	provider: "anthropic" | "openai" | "ollama";
	apiKey: string;
	model: string;
	hotkey: string;
	autoHideSeconds: number;
	persona: "professional" | "friendly" | "minimal";
	sttEngine: SttEngine;
	ttsEngine: TtsEngine;
	ttsVoice: string;
	ttsSpeed: number;
	ttsEnabled: boolean;
	onboardingComplete: boolean;
	budgetWeeklyUsd: number;
	wakeWordEnabled: boolean;
	loaded: boolean;
	loadSettings: () => Promise<void>;
	setOnboardingComplete: (complete: boolean) => void;
	setBudgetWeeklyUsd: (amount: number) => void;
	setWakeWordEnabled: (enabled: boolean) => void;
	setProvider: (provider: SettingsState["provider"]) => void;
	setApiKey: (key: string) => void;
	setModel: (model: string) => void;
	setHotkey: (hotkey: string) => void;
	setAutoHideSeconds: (seconds: number) => void;
	setPersona: (persona: SettingsState["persona"]) => void;
	setSttEngine: (engine: SttEngine) => void;
	setTtsEngine: (engine: TtsEngine) => void;
	setTtsVoice: (voice: string) => void;
	setTtsSpeed: (speed: number) => void;
	setTtsEnabled: (enabled: boolean) => void;
}

function saveToBackend(state: SettingsState) {
	const config: AppConfig = {
		provider: state.provider,
		api_key: state.apiKey,
		model: state.model,
		persona: state.persona,
		hotkey: state.hotkey,
		auto_start: false,
		auto_hide_seconds: state.autoHideSeconds,
		stt_engine: state.sttEngine,
		tts_engine: state.ttsEngine,
		tts_voice: state.ttsVoice,
		tts_speed: state.ttsSpeed,
		tts_enabled: state.ttsEnabled,
		onboarding_complete: state.onboardingComplete,
		budget_weekly_usd: state.budgetWeeklyUsd,
		wake_word_enabled: state.wakeWordEnabled,
	};
	void invoke("save_settings", { config });
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
	provider: "anthropic",
	apiKey: "",
	model: "",
	hotkey: "Alt+Space",
	autoHideSeconds: 8,
	persona: "friendly",
	sttEngine: "auto",
	ttsEngine: "webspeech",
	ttsVoice: "",
	ttsSpeed: 1.0,
	ttsEnabled: true,
	onboardingComplete: false,
	budgetWeeklyUsd: 15.0,
	wakeWordEnabled: false,
	loaded: false,

	loadSettings: async () => {
		try {
			const config = await invoke<AppConfig>("get_settings");
			set({
				provider: config.provider as SettingsState["provider"],
				apiKey: config.api_key,
				model: config.model,
				persona: config.persona as SettingsState["persona"],
				hotkey: config.hotkey,
				autoHideSeconds: config.auto_hide_seconds,
				sttEngine: (config.stt_engine as SttEngine) || "auto",
				ttsEngine: (config.tts_engine as TtsEngine) || "webspeech",
				ttsVoice: config.tts_voice || "",
				ttsSpeed: config.tts_speed || 1.0,
				ttsEnabled: config.tts_enabled ?? true,
				onboardingComplete: config.onboarding_complete ?? false,
				budgetWeeklyUsd: config.budget_weekly_usd || 15.0,
				wakeWordEnabled: config.wake_word_enabled ?? false,
				loaded: true,
			});
		} catch {
			set({ loaded: true });
		}
	},

	setOnboardingComplete: (onboardingComplete) => {
		set({ onboardingComplete });
		saveToBackend({ ...get(), onboardingComplete });
	},
	setBudgetWeeklyUsd: (budgetWeeklyUsd) => {
		set({ budgetWeeklyUsd });
		saveToBackend({ ...get(), budgetWeeklyUsd });
	},
	setProvider: (provider) => {
		set({ provider });
		saveToBackend({ ...get(), provider });
	},
	setApiKey: (apiKey) => {
		set({ apiKey });
		saveToBackend({ ...get(), apiKey });
	},
	setModel: (model) => {
		set({ model });
		saveToBackend({ ...get(), model });
	},
	setHotkey: (hotkey) => {
		set({ hotkey });
		saveToBackend({ ...get(), hotkey });
	},
	setAutoHideSeconds: (autoHideSeconds) => {
		set({ autoHideSeconds });
		saveToBackend({ ...get(), autoHideSeconds });
	},
	setPersona: (persona) => {
		set({ persona });
		saveToBackend({ ...get(), persona });
	},
	setSttEngine: (sttEngine) => {
		set({ sttEngine });
		saveToBackend({ ...get(), sttEngine });
	},
	setTtsEngine: (ttsEngine) => {
		set({ ttsEngine });
		saveToBackend({ ...get(), ttsEngine });
	},
	setTtsVoice: (ttsVoice) => {
		set({ ttsVoice });
		saveToBackend({ ...get(), ttsVoice });
	},
	setTtsSpeed: (ttsSpeed) => {
		set({ ttsSpeed });
		saveToBackend({ ...get(), ttsSpeed });
	},
	setTtsEnabled: (ttsEnabled) => {
		set({ ttsEnabled });
		saveToBackend({ ...get(), ttsEnabled });
	},
	setWakeWordEnabled: (wakeWordEnabled) => {
		set({ wakeWordEnabled });
		saveToBackend({ ...get(), wakeWordEnabled });
	},
}));
