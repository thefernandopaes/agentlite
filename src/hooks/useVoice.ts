import { useCallback, useEffect, useRef, useState } from "react";

interface SpeechRecognitionEvent {
	resultIndex: number;
	results: SpeechRecognitionResultList;
}

interface SpeechRecognitionErrorEvent {
	error: string;
	message: string;
}

interface SpeechRecognitionInstance extends EventTarget {
	continuous: boolean;
	interimResults: boolean;
	lang: string;
	start: () => void;
	stop: () => void;
	abort: () => void;
	onresult: ((event: SpeechRecognitionEvent) => void) | null;
	onerror: ((event: SpeechRecognitionErrorEvent) => void) | null;
	onend: (() => void) | null;
	onstart: (() => void) | null;
	onspeechend: (() => void) | null;
}

declare global {
	interface Window {
		SpeechRecognition: new () => SpeechRecognitionInstance;
		webkitSpeechRecognition: new () => SpeechRecognitionInstance;
	}
}

export type VoiceStatus =
	| "idle"
	| "listening"
	| "processing"
	| "error"
	| "unsupported";

interface UseVoiceOptions {
	onFinalResult?: (text: string) => void;
	onInterimResult?: (text: string) => void;
	silenceTimeout?: number;
	lang?: string;
}

interface UseVoiceReturn {
	status: VoiceStatus;
	transcript: string;
	interimTranscript: string;
	error: string | null;
	isSupported: boolean;
	startListening: () => void;
	stopListening: () => void;
	audioLevel: number;
}

export function useVoice(options: UseVoiceOptions = {}): UseVoiceReturn {
	const {
		onFinalResult,
		onInterimResult,
		silenceTimeout = 2000,
		lang = "en-US",
	} = options;

	const [status, setStatus] = useState<VoiceStatus>("idle");
	const [transcript, setTranscript] = useState("");
	const [interimTranscript, setInterimTranscript] = useState("");
	const [error, setError] = useState<string | null>(null);
	const [audioLevel, setAudioLevel] = useState(0);

	const recognitionRef = useRef<SpeechRecognitionInstance | null>(null);
	const silenceTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
	const audioContextRef = useRef<AudioContext | null>(null);
	const analyserRef = useRef<AnalyserNode | null>(null);
	const animFrameRef = useRef<number>(0);
	const streamRef = useRef<MediaStream | null>(null);
	const isStoppingRef = useRef(false);

	const SpeechRecognitionAPI =
		typeof window !== "undefined"
			? window.SpeechRecognition || window.webkitSpeechRecognition
			: null;

	const isSupported = SpeechRecognitionAPI != null;

	// Audio level monitoring via AnalyserNode
	const startAudioMonitoring = useCallback(async () => {
		try {
			const stream = await navigator.mediaDevices.getUserMedia({
				audio: true,
			});
			streamRef.current = stream;

			const audioCtx = new AudioContext();
			audioContextRef.current = audioCtx;

			const source = audioCtx.createMediaStreamSource(stream);
			const analyser = audioCtx.createAnalyser();
			analyser.fftSize = 256;
			analyser.smoothingTimeConstant = 0.8;
			source.connect(analyser);
			analyserRef.current = analyser;

			const dataArray = new Uint8Array(analyser.frequencyBinCount);

			const updateLevel = () => {
				if (!analyserRef.current) return;
				analyserRef.current.getByteFrequencyData(dataArray);

				// Calculate RMS level normalized to 0-1
				let sum = 0;
				for (let i = 0; i < dataArray.length; i++) {
					const val = (dataArray[i] ?? 0) / 255;
					sum += val * val;
				}
				const rms = Math.sqrt(sum / dataArray.length);
				setAudioLevel(Math.min(1, rms * 3)); // amplify for visual effect

				animFrameRef.current = requestAnimationFrame(updateLevel);
			};
			updateLevel();
		} catch {
			// Mic access denied — audio level stays at 0
		}
	}, []);

	const stopAudioMonitoring = useCallback(() => {
		if (animFrameRef.current) {
			cancelAnimationFrame(animFrameRef.current);
			animFrameRef.current = 0;
		}
		if (audioContextRef.current) {
			void audioContextRef.current.close();
			audioContextRef.current = null;
		}
		if (streamRef.current) {
			for (const track of streamRef.current.getTracks()) {
				track.stop();
			}
			streamRef.current = null;
		}
		analyserRef.current = null;
		setAudioLevel(0);
	}, []);

	const clearSilenceTimer = useCallback(() => {
		if (silenceTimerRef.current) {
			clearTimeout(silenceTimerRef.current);
			silenceTimerRef.current = null;
		}
	}, []);

	const stopListening = useCallback(() => {
		isStoppingRef.current = true;
		clearSilenceTimer();
		if (recognitionRef.current) {
			recognitionRef.current.stop();
		}
		stopAudioMonitoring();
		setStatus("idle");
		setInterimTranscript("");
	}, [clearSilenceTimer, stopAudioMonitoring]);

	const startListening = useCallback(() => {
		if (!SpeechRecognitionAPI) {
			setStatus("unsupported");
			setError("Speech recognition is not supported in this browser.");
			return;
		}

		setError(null);
		setTranscript("");
		setInterimTranscript("");
		isStoppingRef.current = false;

		const recognition = new SpeechRecognitionAPI();
		recognition.continuous = true;
		recognition.interimResults = true;
		recognition.lang = lang;
		recognitionRef.current = recognition;

		recognition.onstart = () => {
			setStatus("listening");
		};

		recognition.onresult = (event: SpeechRecognitionEvent) => {
			clearSilenceTimer();

			let interim = "";
			let final_ = "";

			for (let i = event.resultIndex; i < event.results.length; i++) {
				const result = event.results[i];
				if (result?.[0]) {
					if (result.isFinal) {
						final_ += result[0].transcript;
					} else {
						interim += result[0].transcript;
					}
				}
			}

			if (interim) {
				setInterimTranscript(interim);
				onInterimResult?.(interim);
			}

			if (final_) {
				setTranscript(final_);
				setInterimTranscript("");
				onFinalResult?.(final_);
			}

			// Reset silence timer — finalize after silence
			silenceTimerRef.current = setTimeout(() => {
				if (!isStoppingRef.current) {
					stopListening();
				}
			}, silenceTimeout);
		};

		recognition.onerror = (event: SpeechRecognitionErrorEvent) => {
			if (event.error === "no-speech") {
				// Not a real error — just no speech detected yet
				return;
			}
			if (event.error === "aborted" && isStoppingRef.current) {
				return;
			}
			setStatus("error");
			setError(
				event.error === "not-allowed"
					? "Microphone access denied. Please allow microphone access in your browser settings."
					: `Speech recognition error: ${event.error}`,
			);
			stopAudioMonitoring();
		};

		recognition.onend = () => {
			if (!isStoppingRef.current && status === "listening") {
				// Unexpected end — restart
				try {
					recognition.start();
				} catch {
					setStatus("idle");
				}
			}
		};

		try {
			recognition.start();
			void startAudioMonitoring();
		} catch {
			setError("Failed to start speech recognition.");
			setStatus("error");
		}
	}, [
		SpeechRecognitionAPI,
		lang,
		silenceTimeout,
		clearSilenceTimer,
		onFinalResult,
		onInterimResult,
		stopListening,
		stopAudioMonitoring,
		startAudioMonitoring,
		status,
	]);

	// Cleanup on unmount
	useEffect(() => {
		return () => {
			clearSilenceTimer();
			stopAudioMonitoring();
			if (recognitionRef.current) {
				isStoppingRef.current = true;
				recognitionRef.current.abort();
			}
		};
	}, [clearSilenceTimer, stopAudioMonitoring]);

	return {
		status,
		transcript,
		interimTranscript,
		error,
		isSupported,
		startListening,
		stopListening,
		audioLevel,
	};
}
