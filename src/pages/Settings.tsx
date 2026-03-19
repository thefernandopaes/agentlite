import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import ChannelConnect from "../components/ChannelConnect";
import type { SttEngine, TtsEngine } from "../stores/settings";
import { useSettingsStore } from "../stores/settings";

interface MemoryFact {
	id: string;
	fact: string;
	source: string;
	created_at: number;
}

function Settings() {
	const {
		provider,
		apiKey,
		model,
		hotkey,
		autoHideSeconds,
		persona,
		sttEngine,
		ttsEngine,
		ttsSpeed,
		ttsEnabled,
		setProvider,
		setApiKey,
		setModel,
		setHotkey,
		setAutoHideSeconds,
		setPersona,
		setSttEngine,
		setTtsEngine,
		setTtsSpeed,
		setTtsEnabled,
	} = useSettingsStore();

	return (
		<div className="h-full overflow-y-auto p-6">
			<h1 className="mb-6 text-lg font-semibold text-gray-100">Settings</h1>

			<div className="max-w-lg space-y-6">
				{/* AI Provider */}
				<Section title="AI Provider">
					<select
						value={provider}
						onChange={(e) =>
							setProvider(e.target.value as "anthropic" | "openai" | "ollama")
						}
						aria-label="AI Provider"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
					>
						<option value="anthropic">Anthropic (Claude)</option>
						<option value="openai">OpenAI (GPT)</option>
						<option value="ollama">Ollama (Local)</option>
					</select>
				</Section>

				{/* API Key */}
				{provider !== "ollama" && (
					<Section title="API Key">
						<input
							type="password"
							value={apiKey}
							onChange={(e) => setApiKey(e.target.value)}
							placeholder={`Enter your ${provider === "anthropic" ? "Anthropic" : "OpenAI"} API key`}
							aria-label="API Key"
							className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100 placeholder-gray-500"
						/>
					</Section>
				)}

				{/* Model */}
				<Section title="Model">
					<input
						type="text"
						value={model}
						onChange={(e) => setModel(e.target.value)}
						placeholder={
							provider === "anthropic"
								? "claude-sonnet-4-6"
								: provider === "openai"
									? "gpt-4o"
									: "llama3.2"
						}
						aria-label="Model name"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100 placeholder-gray-500"
					/>
					<p className="mt-1 text-xs text-gray-500">
						Leave empty for the default model.
					</p>
				</Section>

				{/* STT Engine */}
				<Section title="Speech-to-Text Engine">
					<select
						value={sttEngine}
						onChange={(e) => setSttEngine(e.target.value as SttEngine)}
						aria-label="Speech-to-text engine"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
					>
						<option value="auto">
							Automatic (Whisper if available, else browser)
						</option>
						<option value="webspeech">
							Web Speech API (browser native, no download)
						</option>
						<option value="whisper">
							Whisper Local (download model, private)
						</option>
						<option value="openai_cloud">
							OpenAI Cloud (requires API key, most accurate)
						</option>
					</select>
				</Section>

				{/* TTS Engine */}
				<Section title="Text-to-Speech Engine">
					<select
						value={ttsEngine}
						onChange={(e) => setTtsEngine(e.target.value as TtsEngine)}
						aria-label="Text-to-speech engine"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
					>
						<option value="webspeech">
							Browser Speech (built-in, no download)
						</option>
						<option value="openai">
							OpenAI TTS (requires API key, natural)
						</option>
						<option value="kokoro">
							Kokoro Local (download model, private)
						</option>
						<option value="piper">Piper Local (ultra-lightweight)</option>
					</select>
				</Section>

				{/* TTS Speed */}
				<Section title="Speech Speed">
					<div className="flex items-center gap-3">
						<input
							type="range"
							min="0.5"
							max="2.0"
							step="0.1"
							value={ttsSpeed}
							onChange={(e) => setTtsSpeed(Number(e.target.value))}
							aria-label="Speech speed"
							className="flex-1"
						/>
						<span className="w-12 text-sm text-gray-400">{ttsSpeed}x</span>
					</div>
				</Section>

				{/* TTS Enabled */}
				<Section title="Voice Responses">
					<label className="flex cursor-pointer items-center gap-2">
						<input
							type="checkbox"
							checked={ttsEnabled}
							onChange={(e) => setTtsEnabled(e.target.checked)}
							aria-label="Enable voice responses"
							className="rounded"
						/>
						<span className="text-sm text-gray-300">
							Agent speaks responses aloud
						</span>
					</label>
				</Section>

				{/* Hotkey */}
				<Section title="Global Hotkey">
					<input
						type="text"
						value={hotkey}
						onChange={(e) => setHotkey(e.target.value)}
						aria-label="Global hotkey"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
						readOnly
					/>
					<p className="mt-1 text-xs text-gray-500">
						Press Alt+Space anytime to summon the voice assistant.
					</p>
				</Section>

				{/* Auto-hide */}
				<Section title="Auto-hide (seconds)">
					<select
						value={autoHideSeconds}
						onChange={(e) => setAutoHideSeconds(Number(e.target.value))}
						aria-label="Auto-hide duration"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
					>
						<option value={5}>5 seconds</option>
						<option value={8}>8 seconds (default)</option>
						<option value={15}>15 seconds</option>
						<option value={0}>Never</option>
					</select>
				</Section>

				{/* Persona */}
				<Section title="Personality">
					<select
						value={persona}
						onChange={(e) =>
							setPersona(
								e.target.value as "professional" | "friendly" | "minimal",
							)
						}
						aria-label="Agent personality"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100"
					>
						<option value="professional">Professional</option>
						<option value="friendly">Friendly</option>
						<option value="minimal">Minimal</option>
					</select>
				</Section>
				{/* Auto-start */}
				<AutoStartSection />

				{/* Wake Word */}
				<WakeWordSection />

				{/* Memory */}
				<MemorySection />

				{/* Channels */}
				<Section title="Channel Integrations">
					<ChannelConnect />
				</Section>
			</div>
		</div>
	);
}

function AutoStartSection() {
	const [enabled, setEnabled] = useState(false);
	const [error, setError] = useState<string | null>(null);

	useEffect(() => {
		void invoke<boolean>("get_autostart_enabled")
			.then(setEnabled)
			.catch(() => {});
	}, []);

	const toggle = useCallback(async (value: boolean) => {
		try {
			await invoke("set_autostart_enabled", { enabled: value });
			setEnabled(value);
			setError(null);
		} catch (e) {
			setError(
				typeof e === "string" ? e : "Failed to change autostart setting.",
			);
		}
	}, []);

	return (
		<fieldset className="m-0 border-none p-0">
			<legend className="mb-1.5 block text-sm font-medium text-gray-300">
				Startup
			</legend>
			<label className="flex cursor-pointer items-center gap-2">
				<input
					type="checkbox"
					checked={enabled}
					onChange={(e) => void toggle(e.target.checked)}
					aria-label="Start on boot"
					className="rounded"
				/>
				<span className="text-sm text-gray-300">
					Launch AgentLite when computer starts
				</span>
			</label>
			{error && <p className="mt-1 text-xs text-red-400">{error}</p>}
		</fieldset>
	);
}

function WakeWordSection() {
	const { wakeWordEnabled, setWakeWordEnabled } = useSettingsStore();
	const [status, setStatus] = useState<{
		available: boolean;
		running: boolean;
	} | null>(null);

	const loadStatus = useCallback(async () => {
		try {
			const s = await invoke<{
				available: boolean;
				enabled: boolean;
				running: boolean;
			}>("get_wake_word_status");
			setStatus(s);
		} catch {
			// ignore
		}
	}, []);

	useEffect(() => {
		void loadStatus();
	}, [loadStatus]);

	const toggle = useCallback(
		async (enabled: boolean) => {
			try {
				if (enabled) {
					await invoke("enable_wake_word");
				} else {
					await invoke("disable_wake_word");
				}
				setWakeWordEnabled(enabled);
				void loadStatus();
			} catch (e) {
				setError(typeof e === "string" ? e : "Failed to toggle wake word.");
			}
		},
		[setWakeWordEnabled, loadStatus],
	);

	const [error, setError] = useState<string | null>(null);

	return (
		<fieldset className="m-0 border-none p-0">
			<legend className="mb-1.5 block text-sm font-medium text-gray-300">
				Wake Word (V2)
			</legend>

			<label className="flex cursor-pointer items-center gap-2">
				<input
					type="checkbox"
					checked={wakeWordEnabled}
					onChange={(e) => void toggle(e.target.checked)}
					aria-label="Enable Hey Agent wake word"
					className="rounded"
				/>
				<span className="text-sm text-gray-300">
					Enable &quot;Hey Agent&quot; wake word
				</span>
			</label>

			{wakeWordEnabled && (
				<div className="mt-2 rounded-lg border border-amber-700/30 bg-amber-950/20 p-3">
					<p className="text-xs text-amber-300">
						Your microphone will stay active to listen for &quot;Hey
						Agent&quot;. Audio is processed 100% locally by Picovoice Porcupine
						and is never sent to any server.
					</p>
				</div>
			)}

			{status !== null && !status.available && (
				<p className="mt-2 text-xs text-gray-500">
					Wake word detection requires the Picovoice Porcupine library. Use the
					keyboard shortcut (Ctrl+Shift+A) instead.
				</p>
			)}

			{error && <p className="mt-2 text-xs text-red-400">{error}</p>}
		</fieldset>
	);
}

function MemorySection() {
	const [facts, setFacts] = useState<MemoryFact[]>([]);
	const [newFact, setNewFact] = useState("");

	const loadFacts = useCallback(async () => {
		try {
			const data = await invoke<MemoryFact[]>("get_memory_facts");
			setFacts(data);
		} catch {
			// ignore
		}
	}, []);

	useEffect(() => {
		void loadFacts();
	}, [loadFacts]);

	const addFact = useCallback(async () => {
		const trimmed = newFact.trim();
		if (!trimmed) return;
		try {
			await invoke("add_memory_fact", { fact: trimmed });
			setNewFact("");
			void loadFacts();
		} catch {
			// ignore
		}
	}, [newFact, loadFacts]);

	const deleteFact = useCallback(
		async (id: string) => {
			try {
				await invoke("delete_memory_fact", { id });
				void loadFacts();
			} catch {
				// ignore
			}
		},
		[loadFacts],
	);

	const forgetAll = useCallback(async () => {
		try {
			await invoke("forget_everything");
			setFacts([]);
		} catch {
			// ignore
		}
	}, []);

	return (
		<fieldset className="m-0 border-none p-0">
			<legend className="mb-1.5 block text-sm font-medium text-gray-300">
				Memory
			</legend>
			<p className="mb-3 text-xs text-gray-500">
				Facts the agent remembers about you. These persist across conversations.
			</p>

			{/* Add fact */}
			<div className="mb-3 flex gap-2">
				<input
					type="text"
					value={newFact}
					onChange={(e) => setNewFact(e.target.value)}
					onKeyDown={(e) => {
						if (e.key === "Enter") void addFact();
					}}
					placeholder="Add a fact (e.g., 'I prefer metric units')"
					aria-label="New memory fact"
					className="flex-1 rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100 placeholder-gray-500 outline-none focus:border-blue-500"
				/>
				<button
					type="button"
					onClick={() => void addFact()}
					disabled={!newFact.trim()}
					className="rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
				>
					Add
				</button>
			</div>

			{/* Facts list */}
			{facts.length > 0 ? (
				<div className="space-y-1.5">
					{facts.map((f) => (
						<div
							key={f.id}
							className="flex items-center justify-between rounded-lg bg-gray-800/50 px-3 py-2"
						>
							<span className="text-sm text-gray-300">{f.fact}</span>
							<button
								type="button"
								onClick={() => void deleteFact(f.id)}
								aria-label={`Delete fact: ${f.fact}`}
								className="ml-2 text-xs text-gray-500 hover:text-red-400"
							>
								✕
							</button>
						</div>
					))}
				</div>
			) : (
				<p className="text-xs text-gray-600">
					No facts stored yet. The agent will learn from your conversations.
				</p>
			)}

			{/* Forget all */}
			{facts.length > 0 && (
				<button
					type="button"
					onClick={() => void forgetAll()}
					className="mt-3 text-xs text-red-400 hover:text-red-300"
				>
					Forget everything
				</button>
			)}
		</fieldset>
	);
}

function Section({
	title,
	children,
}: {
	title: string;
	children: React.ReactNode;
}) {
	return (
		<fieldset className="m-0 border-none p-0">
			<legend className="mb-1.5 block text-sm font-medium text-gray-300">
				{title}
			</legend>
			{children}
		</fieldset>
	);
}

export default Settings;
