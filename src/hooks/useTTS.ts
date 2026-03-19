import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { useSettingsStore } from "../stores/settings";

export type TtsStatus = "idle" | "speaking" | "loading" | "error";

interface UseTTSReturn {
	status: TtsStatus;
	speak: (text: string) => void;
	stop: () => void;
	isSpeaking: boolean;
}

export function useTTS(): UseTTSReturn {
	const [status, setStatus] = useState<TtsStatus>("idle");
	const ttsEngine = useSettingsStore((s) => s.ttsEngine);
	const utteranceRef = useRef<SpeechSynthesisUtterance | null>(null);
	const audioRef = useRef<HTMLAudioElement | null>(null);
	const queueRef = useRef<string[]>([]);
	const isProcessingRef = useRef(false);
	const abortedRef = useRef(false);

	const stopWebSpeech = useCallback(() => {
		if (utteranceRef.current) {
			window.speechSynthesis.cancel();
			utteranceRef.current = null;
		}
	}, []);

	const stopAudioElement = useCallback(() => {
		if (audioRef.current) {
			audioRef.current.pause();
			audioRef.current.src = "";
			audioRef.current = null;
		}
	}, []);

	const stop = useCallback(() => {
		abortedRef.current = true;
		queueRef.current = [];
		isProcessingRef.current = false;
		stopWebSpeech();
		stopAudioElement();
		setStatus("idle");
	}, [stopWebSpeech, stopAudioElement]);

	const speakWithWebSpeech = useCallback(
		(text: string): Promise<void> => {
			return new Promise((resolve, reject) => {
				if (!window.speechSynthesis) {
					reject(new Error("Web Speech synthesis not available"));
					return;
				}

				stopWebSpeech();
				const utterance = new SpeechSynthesisUtterance(text);
				utterance.rate = 1.0;
				utterance.pitch = 1.0;
				utteranceRef.current = utterance;

				utterance.onend = () => {
					utteranceRef.current = null;
					resolve();
				};
				utterance.onerror = (e) => {
					utteranceRef.current = null;
					if (e.error === "canceled" || e.error === "interrupted") {
						resolve();
					} else {
						reject(new Error(`TTS error: ${e.error}`));
					}
				};

				window.speechSynthesis.speak(utterance);
			});
		},
		[stopWebSpeech],
	);

	const speakWithBackend = useCallback(
		async (text: string, engine: string): Promise<void> => {
			const audioBytes = await invoke<number[]>("synthesize_speech", {
				text,
				engine,
				voice: "",
				speed: 1.0,
			});

			const uint8 = new Uint8Array(audioBytes);
			const blob = new Blob([uint8], { type: "audio/mp3" });
			const url = URL.createObjectURL(blob);

			return new Promise((resolve, reject) => {
				const audio = new Audio(url);
				audioRef.current = audio;

				audio.onended = () => {
					URL.revokeObjectURL(url);
					audioRef.current = null;
					resolve();
				};
				audio.onerror = () => {
					URL.revokeObjectURL(url);
					audioRef.current = null;
					reject(new Error("Audio playback failed"));
				};

				audio.play().catch((e) => {
					URL.revokeObjectURL(url);
					audioRef.current = null;
					reject(e as Error);
				});
			});
		},
		[],
	);

	const processQueue = useCallback(async () => {
		if (isProcessingRef.current) return;
		isProcessingRef.current = true;
		abortedRef.current = false;

		while (queueRef.current.length > 0 && !abortedRef.current) {
			const sentence = queueRef.current.shift();
			if (!sentence) continue;

			setStatus("speaking");

			try {
				if (ttsEngine === "webspeech") {
					await speakWithWebSpeech(sentence);
				} else {
					await speakWithBackend(sentence, ttsEngine);
				}
			} catch {
				// On error, fall back to web speech
				try {
					await speakWithWebSpeech(sentence);
				} catch {
					// Give up on this sentence
				}
			}
		}

		isProcessingRef.current = false;
		if (!abortedRef.current) {
			setStatus("idle");
		}
	}, [ttsEngine, speakWithWebSpeech, speakWithBackend]);

	const speak = useCallback(
		(text: string) => {
			// Split text into sentences for streaming-like behavior
			const sentences = text
				.split(/(?<=[.!?])\s+/)
				.filter((s) => s.trim().length > 0);

			if (sentences.length === 0) return;

			queueRef.current.push(...sentences);
			void processQueue();
		},
		[processQueue],
	);

	// Cleanup on unmount
	useEffect(() => {
		return () => {
			window.speechSynthesis?.cancel();
			if (audioRef.current) {
				audioRef.current.pause();
				audioRef.current.src = "";
			}
		};
	}, []);

	return {
		status,
		speak,
		stop,
		isSpeaking: status === "speaking",
	};
}
