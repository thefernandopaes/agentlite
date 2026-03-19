import { useCallback, useEffect, useRef, useState } from "react";
import ActionCard from "../components/ActionCard";
import ChatBubble from "../components/ChatBubble";
import TextInput from "../components/TextInput";
import type { OrbState } from "../components/VoiceOrb";
import VoiceOrb from "../components/VoiceOrb";
import { useTTS } from "../hooks/useTTS";
import { useVoice } from "../hooks/useVoice";
import { useAgentStore } from "../stores/agent";
import { useSettingsStore } from "../stores/settings";

function Chat() {
	const {
		messages,
		sendMessage,
		isLoading,
		pendingAction,
		approveAction,
		denyAction,
	} = useAgentStore();
	const ttsEnabled = useSettingsStore((s) => s.ttsEnabled);
	const scrollRef = useRef<HTMLDivElement>(null);
	const messageCount = messages.length;
	const [voiceActive, setVoiceActive] = useState(false);
	const lastSpokenIdRef = useRef<string>("");
	const lastMessage = messages[messages.length - 1];

	const { speak, stop: stopTTS, isSpeaking } = useTTS();

	const handleVoiceResult = useCallback(
		(text: string) => {
			stopTTS();
			void sendMessage(text);
		},
		[sendMessage, stopTTS],
	);

	const {
		status: voiceStatus,
		interimTranscript,
		error: voiceError,
		isSupported: voiceSupported,
		startListening,
		stopListening,
		audioLevel,
	} = useVoice({
		onFinalResult: handleVoiceResult,
		silenceTimeout: 2000,
	});

	// biome-ignore lint/correctness/useExhaustiveDependencies: scroll on new messages
	useEffect(() => {
		scrollRef.current?.scrollTo({
			top: scrollRef.current.scrollHeight,
			behavior: "smooth",
		});
	}, [messageCount]);

	const handleSend = useCallback(
		(text: string) => {
			stopTTS();
			void sendMessage(text);
		},
		[sendMessage, stopTTS],
	);

	const toggleVoice = useCallback(() => {
		if (isSpeaking) {
			stopTTS();
			return;
		}
		if (voiceActive) {
			stopListening();
			setVoiceActive(false);
		} else {
			startListening();
			setVoiceActive(true);
		}
	}, [voiceActive, isSpeaking, startListening, stopListening, stopTTS]);

	// TTS: speak new assistant responses
	useEffect(() => {
		if (
			lastMessage &&
			lastMessage.role === "assistant" &&
			lastMessage.id !== lastSpokenIdRef.current &&
			ttsEnabled &&
			voiceActive
		) {
			lastSpokenIdRef.current = lastMessage.id;
			speak(lastMessage.content);
		}
	}, [lastMessage, ttsEnabled, voiceActive, speak]);

	// Resume listening after TTS finishes (if voice is active)
	useEffect(() => {
		if (!isSpeaking && !isLoading && voiceActive && voiceSupported) {
			startListening();
		}
	}, [isSpeaking, isLoading, voiceActive, voiceSupported, startListening]);

	// Stop voice on unmount
	const stopListeningRef = useRef(stopListening);
	stopListeningRef.current = stopListening;
	useEffect(() => {
		return () => {
			stopListeningRef.current();
		};
	}, []);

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

	return (
		<div className="flex h-full flex-col">
			{/* Header */}
			<header className="flex items-center justify-between border-b border-gray-800 px-6 py-3">
				<h1 className="text-lg font-semibold text-gray-100">Chat</h1>
				<VoiceOrb
					state={orbState}
					size="small"
					audioLevel={audioLevel}
					onClick={voiceSupported ? toggleVoice : undefined}
				/>
			</header>

			{/* Messages */}
			<div ref={scrollRef} className="flex-1 space-y-3 overflow-y-auto p-6">
				{messages.length === 0 && (
					<div className="flex h-full flex-col items-center justify-center gap-4 text-gray-500">
						<VoiceOrb
							state="idle"
							size="large"
							audioLevel={0}
							onClick={voiceSupported ? toggleVoice : undefined}
						/>
						<p className="text-center text-sm">
							{voiceSupported
								? "Click the orb or press Alt+Space to start talking."
								: "Type a message below to get started."}
						</p>
					</div>
				)}
				{messages.map((msg) => (
					<ChatBubble key={msg.id} role={msg.role} content={msg.content} />
				))}

				{/* Interim voice transcript */}
				{interimTranscript && (
					<div className="flex justify-end">
						<div className="max-w-[75%] rounded-2xl bg-blue-600/50 px-4 py-2.5 text-sm italic text-blue-100">
							{interimTranscript}...
						</div>
					</div>
				)}

				{isLoading && (
					<div className="flex justify-start">
						<div className="rounded-2xl bg-gray-800 px-4 py-2.5 text-sm text-gray-400">
							Thinking...
						</div>
					</div>
				)}

				{/* Pending action */}
				{pendingAction && (
					<div className="px-2">
						<ActionCard
							description={pendingAction.description}
							toolName={pendingAction.toolName}
							onApprove={() => void approveAction()}
							onDeny={() => void denyAction()}
						/>
					</div>
				)}

				{voiceError && (
					<div className="rounded-lg bg-red-900/30 p-2.5 text-center text-xs text-red-300">
						{voiceError}
					</div>
				)}
			</div>

			{/* Input */}
			<div className="border-t border-gray-800 p-4">
				<TextInput onSend={handleSend} />
			</div>
		</div>
	);
}

export default Chat;
