import { invoke } from "@tauri-apps/api/core";
import { useCallback, useState } from "react";
import VoiceOrb from "../components/VoiceOrb";
import { useVoice } from "../hooks/useVoice";
import { useSettingsStore } from "../stores/settings";

type Step = 1 | 2 | 3 | 4;

function Onboarding() {
	const [step, setStep] = useState<Step>(1);

	return (
		<div className="flex h-screen flex-col items-center justify-center bg-gray-950 text-gray-100">
			{/* Progress dots */}
			<div className="mb-8 flex gap-2">
				{[1, 2, 3, 4].map((s) => (
					<div
						key={s}
						className={`h-2 w-2 rounded-full transition-colors ${s <= step ? "bg-blue-500" : "bg-gray-700"}`}
					/>
				))}
			</div>

			<div className="w-full max-w-lg px-6">
				{step === 1 && <StepVoiceTest onNext={() => setStep(2)} />}
				{step === 2 && <StepProvider onNext={() => setStep(3)} />}
				{step === 3 && <StepBudget onNext={() => setStep(4)} />}
				{step === 4 && <StepActivation />}
			</div>
		</div>
	);
}

// --- Step 1: Voice Test ---
function StepVoiceTest({ onNext }: { onNext: () => void }) {
	const [voiceTested, setVoiceTested] = useState(false);
	const [heard, setHeard] = useState("");

	const handleResult = useCallback((text: string) => {
		setHeard(text);
		setVoiceTested(true);
	}, []);

	const {
		status,
		isSupported,
		startListening,
		stopListening,
		interimTranscript,
		audioLevel,
	} = useVoice({ onFinalResult: handleResult, silenceTimeout: 2000 });

	return (
		<div className="flex flex-col items-center gap-6 text-center">
			<h1 className="text-2xl font-bold">Welcome to AgentLite!</h1>
			<p className="text-gray-400">
				Let&apos;s make sure we can hear each other. Click the orb and say
				something!
			</p>

			<VoiceOrb
				state={
					voiceTested ? "idle" : status === "listening" ? "listening" : "idle"
				}
				size="large"
				audioLevel={audioLevel}
				onClick={
					status === "listening"
						? stopListening
						: isSupported
							? startListening
							: undefined
				}
			/>

			{interimTranscript && (
				<p className="text-sm text-gray-400 italic">{interimTranscript}...</p>
			)}

			{voiceTested && (
				<div className="animate-slide-up rounded-lg bg-green-900/30 p-3">
					<p className="text-sm text-green-300">
						I heard: &quot;{heard}&quot; — great, voice works!
					</p>
				</div>
			)}

			{!isSupported && (
				<p className="text-sm text-amber-400">
					Voice not available in this browser. You can still use text input.
				</p>
			)}

			<button
				type="button"
				onClick={onNext}
				className="rounded-lg bg-blue-600 px-6 py-2.5 text-sm font-medium text-white transition-colors hover:bg-blue-700"
			>
				{voiceTested || !isSupported ? "Next" : "Skip voice test"}
			</button>
		</div>
	);
}

// --- Step 2: AI Provider ---
function StepProvider({ onNext }: { onNext: () => void }) {
	const { provider, apiKey, setProvider, setApiKey } = useSettingsStore();
	const [testing, setTesting] = useState(false);
	const [testResult, setTestResult] = useState<string | null>(null);

	const testConnection = useCallback(async () => {
		setTesting(true);
		setTestResult(null);
		try {
			const response = await invoke<{ type: string; content?: string }>(
				"send_message",
				{ message: "Say hello in one sentence." },
			);
			if (response.type === "Text" && response.content) {
				setTestResult("Connected! Your AI is ready.");
			} else {
				setTestResult("Connected!");
			}
		} catch (e) {
			setTestResult(
				typeof e === "string" ? e : "Connection failed. Check your API key.",
			);
		}
		setTesting(false);
	}, []);

	const providers = [
		{
			id: "anthropic" as const,
			name: "Anthropic",
			sub: "Claude",
			needsKey: true,
		},
		{
			id: "openai" as const,
			name: "OpenAI",
			sub: "GPT",
			needsKey: true,
		},
		{
			id: "ollama" as const,
			name: "Ollama",
			sub: "Local & Free",
			needsKey: false,
		},
	];

	return (
		<div className="flex flex-col items-center gap-6 text-center">
			<h1 className="text-2xl font-bold">Connect an AI Brain</h1>
			<p className="text-gray-400">Choose your AI provider.</p>

			<div className="flex w-full gap-3">
				{providers.map((p) => (
					<button
						key={p.id}
						type="button"
						onClick={() => setProvider(p.id)}
						className={`flex-1 rounded-xl border-2 p-4 text-left transition-colors ${
							provider === p.id
								? "border-blue-500 bg-blue-950/30"
								: "border-gray-700 bg-gray-900 hover:border-gray-600"
						}`}
					>
						<div className="text-sm font-semibold text-gray-100">{p.name}</div>
						<div className="text-xs text-gray-500">{p.sub}</div>
					</button>
				))}
			</div>

			{providers.find((p) => p.id === provider)?.needsKey && (
				<div className="w-full">
					<input
						type="password"
						value={apiKey}
						onChange={(e) => setApiKey(e.target.value)}
						placeholder={`Enter your ${provider === "anthropic" ? "Anthropic" : "OpenAI"} API key`}
						aria-label="API Key"
						className="w-full rounded-lg border border-gray-700 bg-gray-800 px-3 py-2.5 text-sm text-gray-100 placeholder-gray-500 outline-none focus:border-blue-500"
					/>
				</div>
			)}

			{apiKey && (
				<button
					type="button"
					onClick={() => void testConnection()}
					disabled={testing}
					className="text-sm text-blue-400 hover:text-blue-300 disabled:text-gray-500"
				>
					{testing ? "Testing..." : "Test connection"}
				</button>
			)}

			{testResult && (
				<p
					className={`text-sm ${testResult.includes("Connected") ? "text-green-400" : "text-red-400"}`}
				>
					{testResult}
				</p>
			)}

			<button
				type="button"
				onClick={onNext}
				disabled={
					!apiKey && providers.find((p) => p.id === provider)?.needsKey === true
				}
				className="rounded-lg bg-blue-600 px-6 py-2.5 text-sm font-medium text-white transition-colors hover:bg-blue-700 disabled:opacity-50"
			>
				Next
			</button>
		</div>
	);
}

// --- Step 3: Budget ---
function StepBudget({ onNext }: { onNext: () => void }) {
	const { budgetWeeklyUsd, setBudgetWeeklyUsd } = useSettingsStore();

	const presets = [
		{ label: "Light", amount: 5 },
		{ label: "Regular", amount: 15 },
		{ label: "Power", amount: 50 },
	];

	return (
		<div className="flex flex-col items-center gap-6 text-center">
			<h1 className="text-2xl font-bold">Set Your Budget</h1>
			<p className="text-gray-400">
				How much would you like to spend per week? I&apos;ll never go over.
			</p>

			<div className="flex w-full gap-3">
				{presets.map((p) => (
					<button
						key={p.amount}
						type="button"
						onClick={() => setBudgetWeeklyUsd(p.amount)}
						className={`flex-1 rounded-xl border-2 p-4 transition-colors ${
							budgetWeeklyUsd === p.amount
								? "border-blue-500 bg-blue-950/30"
								: "border-gray-700 bg-gray-900 hover:border-gray-600"
						}`}
					>
						<div className="text-lg font-bold text-gray-100">${p.amount}</div>
						<div className="text-xs text-gray-500">{p.label}</div>
					</button>
				))}
			</div>

			<div className="flex w-full items-center gap-3">
				<span className="text-sm text-gray-500">$1</span>
				<input
					type="range"
					min="1"
					max="100"
					step="1"
					value={budgetWeeklyUsd}
					onChange={(e) => setBudgetWeeklyUsd(Number(e.target.value))}
					aria-label="Weekly budget"
					className="flex-1"
				/>
				<span className="text-sm text-gray-500">$100</span>
			</div>

			<p className="text-lg font-semibold text-blue-400">
				${budgetWeeklyUsd}/week
			</p>

			<button
				type="button"
				onClick={onNext}
				className="rounded-lg bg-blue-600 px-6 py-2.5 text-sm font-medium text-white transition-colors hover:bg-blue-700"
			>
				Next
			</button>
		</div>
	);
}

// --- Step 4: Activation Tutorial ---
function StepActivation() {
	const { persona, setPersona, setOnboardingComplete } = useSettingsStore();
	const [practiced, setPracticed] = useState(false);

	const finishOnboarding = useCallback(() => {
		setOnboardingComplete(true);
	}, [setOnboardingComplete]);

	return (
		<div className="flex flex-col items-center gap-6 text-center">
			<h1 className="text-2xl font-bold">You&apos;re All Set!</h1>

			<div className="rounded-xl border border-gray-700 bg-gray-900 p-6">
				<p className="mb-2 text-sm text-gray-400">
					Press this anytime to summon me:
				</p>
				<kbd className="rounded-lg bg-gray-800 px-4 py-2 text-lg font-mono font-bold text-blue-400">
					Alt + Space
				</kbd>
			</div>

			<p className="text-sm text-gray-400">
				Try it now! The floating orb should appear.
			</p>

			{!practiced && (
				<button
					type="button"
					onClick={() => setPracticed(true)}
					className="text-sm text-gray-500 hover:text-gray-400"
				>
					I tried it, it works!
				</button>
			)}

			{practiced && (
				<p className="text-sm text-green-400">Great, you&apos;re ready!</p>
			)}

			{/* Persona picker */}
			<div className="w-full">
				<p className="mb-2 text-sm text-gray-400">How should I talk to you?</p>
				<div className="flex gap-3">
					{(["professional", "friendly", "minimal"] as const).map((p) => (
						<button
							key={p}
							type="button"
							onClick={() => setPersona(p)}
							className={`flex-1 rounded-xl border-2 px-3 py-3 text-sm capitalize transition-colors ${
								persona === p
									? "border-blue-500 bg-blue-950/30 text-blue-300"
									: "border-gray-700 bg-gray-900 text-gray-400 hover:border-gray-600"
							}`}
						>
							{p}
						</button>
					))}
				</div>
			</div>

			<button
				type="button"
				onClick={finishOnboarding}
				className="rounded-lg bg-green-600 px-8 py-3 text-sm font-medium text-white transition-colors hover:bg-green-700"
			>
				Start using AgentLite
			</button>
		</div>
	);
}

export default Onboarding;
