import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useCallback, useEffect, useRef, useState } from "react";
import ActionCard from "../components/ActionCard";
import BudgetMeter from "../components/BudgetMeter";
import TextInput from "../components/TextInput";
import type { OrbState } from "../components/VoiceOrb";
import VoiceOrb from "../components/VoiceOrb";
import { useAutoHide } from "../hooks/useAutoHide";
import { useBudget } from "../hooks/useBudget";
import { useTTS } from "../hooks/useTTS";
import { useVoice } from "../hooks/useVoice";
import { useAgentStore } from "../stores/agent";
import { useSettingsStore } from "../stores/settings";
import { useWindowStore } from "../stores/window";

function isConfirmation(text: string): "yes" | "no" | null {
	const lower = text.toLowerCase().trim();
	if (/^(yes|yeah|yep|sure|go ahead|do it|confirm|okay|ok|yea)/.test(lower))
		return "yes";
	if (/^(no|nope|cancel|stop|don't|never mind|nevermind)/.test(lower))
		return "no";
	return null;
}

function FloatingOrb() {
	const { setMode } = useWindowStore();
	const {
		messages,
		sendMessage,
		isLoading,
		pendingAction,
		approveAction,
		denyAction,
	} = useAgentStore();
	const ttsEnabled = useSettingsStore((s) => s.ttsEnabled);
	const lastMessage = messages[messages.length - 1];
	const [showTextInput, setShowTextInput] = useState(false);
	const { resetTimer, clearTimer } = useAutoHide(!isLoading);
	const lastSpokenIdRef = useRef<string>("");
	const { spent, limit } = useBudget();

	const { speak, stop: stopTTS, isSpeaking } = useTTS();

	const handleVoiceResult = useCallback(
		(text: string) => {
			stopTTS();
			// Check if this is a yes/no response to a pending action
			if (pendingAction) {
				const confirmation = isConfirmation(text);
				if (confirmation === "yes") {
					void approveAction();
					return;
				}
				if (confirmation === "no") {
					void denyAction();
					return;
				}
			}
			void sendMessage(text);
		},
		[sendMessage, stopTTS, pendingAction, approveAction, denyAction],
	);

	const {
		status: voiceStatus,
		interimTranscript,
		transcript,
		error: voiceError,
		isSupported: voiceSupported,
		startListening,
		stopListening,
		audioLevel,
	} = useVoice({
		onFinalResult: handleVoiceResult,
		silenceTimeout: 2000,
	});

	// Store refs for mount-only effect
	const startListeningRef = useRef(startListening);
	const stopListeningRef = useRef(stopListening);
	const voiceSupportedRef = useRef(voiceSupported);
	startListeningRef.current = startListening;
	stopListeningRef.current = stopListening;
	voiceSupportedRef.current = voiceSupported;

	useEffect(() => {
		setMode("floating");
	}, [setMode]);

	// Auto-start listening on mount
	useEffect(() => {
		if (voiceSupportedRef.current) {
			startListeningRef.current();
		}
		return () => {
			stopListeningRef.current();
		};
	}, []);

	// TTS: speak new assistant responses, then resume listening
	useEffect(() => {
		if (
			lastMessage &&
			lastMessage.role === "assistant" &&
			lastMessage.id !== lastSpokenIdRef.current &&
			ttsEnabled &&
			!showTextInput
		) {
			lastSpokenIdRef.current = lastMessage.id;
			speak(lastMessage.content);
		}
	}, [lastMessage, ttsEnabled, showTextInput, speak]);

	// Resume listening after TTS finishes
	useEffect(() => {
		if (
			!isSpeaking &&
			!isLoading &&
			voiceSupported &&
			!showTextInput &&
			lastSpokenIdRef.current !== ""
		) {
			startListening();
		}
	}, [isSpeaking, isLoading, voiceSupported, showTextInput, startListening]);

	// Reset auto-hide when TTS finishes
	useEffect(() => {
		if (!isLoading && !isSpeaking && messages.length > 0) {
			resetTimer();
		}
	}, [isLoading, isSpeaking, messages.length, resetTimer]);

	// Cancel auto-hide while agent is thinking or speaking
	useEffect(() => {
		if (isLoading || isSpeaking) {
			clearTimer();
		}
	}, [isLoading, isSpeaking, clearTimer]);

	const handleEscape = useCallback(() => {
		stopTTS();
		void getCurrentWebviewWindow().hide();
	}, [stopTTS]);

	useEffect(() => {
		const onKeyDown = (e: KeyboardEvent) => {
			if (e.key === "Escape") handleEscape();
		};
		window.addEventListener("keydown", onKeyDown);
		return () => window.removeEventListener("keydown", onKeyDown);
	}, [handleEscape]);

	const handleSend = useCallback(
		(text: string) => {
			stopTTS();
			void sendMessage(text);
			clearTimer();
		},
		[sendMessage, clearTimer, stopTTS],
	);

	const toggleTextInput = useCallback(() => {
		setShowTextInput((prev) => {
			if (!prev) {
				stopListening();
				stopTTS();
			} else if (voiceSupported) {
				startListening();
			}
			return !prev;
		});
	}, [voiceSupported, startListening, stopListening, stopTTS]);

	// Derive orb state
	let orbState: OrbState = "idle";
	if (isLoading) {
		orbState = "thinking";
	} else if (isSpeaking) {
		orbState = "speaking";
	} else if (voiceStatus === "listening") {
		orbState = "listening";
	} else if (voiceStatus === "error") {
		orbState = "error";
	}

	const displayTranscript = interimTranscript || transcript;

	return (
		<div className="floating-window no-select flex h-screen flex-col items-center justify-center p-4">
			<div className="glass-panel animate-window-appear flex w-full max-w-sm flex-col items-center gap-3 rounded-2xl p-6">
				<VoiceOrb
					state={orbState}
					size="large"
					audioLevel={audioLevel}
					onClick={
						isSpeaking
							? stopTTS
							: voiceStatus === "listening"
								? stopListening
								: voiceSupported && !showTextInput
									? startListening
									: undefined
					}
				/>

				{/* Live transcription */}
				{displayTranscript && (
					<div className="animate-slide-up w-full rounded-lg bg-gray-800/50 p-2.5 text-center text-sm text-gray-300">
						{displayTranscript}
						{interimTranscript && (
							<span className="ml-1 animate-pulse text-gray-500">...</span>
						)}
					</div>
				)}

				{/* Agent response */}
				{lastMessage && lastMessage.role === "assistant" && (
					<div className="animate-slide-up max-h-32 w-full overflow-y-auto rounded-lg bg-gray-800/50 p-3 text-center text-sm text-gray-200">
						{lastMessage.content}
					</div>
				)}

				{/* Pending action confirmation */}
				{pendingAction && (
					<ActionCard
						description={pendingAction.description}
						toolName={pendingAction.toolName}
						onApprove={() => void approveAction()}
						onDeny={() => void denyAction()}
						compact
					/>
				)}

				{/* Error message */}
				{voiceError && (
					<div className="w-full rounded-lg bg-red-900/30 p-2.5 text-center text-xs text-red-300">
						{voiceError}
					</div>
				)}

				{/* Text input (toggled) */}
				{showTextInput && (
					<TextInput onSend={handleSend} placeholder="Type a message..." />
				)}

				{/* Bottom bar */}
				<div className="flex w-full items-center justify-between px-1">
					<button
						type="button"
						onClick={toggleTextInput}
						aria-label={showTextInput ? "Switch to voice" : "Switch to typing"}
						className="text-xs text-gray-500 transition-colors hover:text-gray-300"
					>
						{showTextInput ? "🎤 Voice" : "⌨ Type"}
					</button>
					{!voiceSupported && !showTextInput ? (
						<span className="text-xs text-gray-600">
							Voice not available — use keyboard
						</span>
					) : (
						<BudgetMeter spent={spent} limit={limit} compact />
					)}
				</div>
			</div>
		</div>
	);
}

export default FloatingOrb;
