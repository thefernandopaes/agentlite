/**
 * Audio recording utilities for capturing microphone input
 * and converting to WAV format for Whisper STT.
 */

export async function requestMicrophoneAccess(): Promise<MediaStream | null> {
	try {
		return await navigator.mediaDevices.getUserMedia({ audio: true });
	} catch {
		return null;
	}
}

/**
 * Record audio from the microphone and return as WAV bytes.
 * Resolves when recording is stopped via the returned stop function.
 */
export function createAudioRecorder(): {
	start: () => Promise<void>;
	stop: () => Promise<Blob>;
	getStream: () => MediaStream | null;
} {
	let mediaRecorder: MediaRecorder | null = null;
	let stream: MediaStream | null = null;
	let chunks: Blob[] = [];

	return {
		start: async () => {
			stream = await navigator.mediaDevices.getUserMedia({
				audio: {
					sampleRate: 16000,
					channelCount: 1,
					echoCancellation: true,
					noiseSuppression: true,
				},
			});

			chunks = [];
			mediaRecorder = new MediaRecorder(stream, {
				mimeType: getSupportedMimeType(),
			});

			mediaRecorder.ondataavailable = (e) => {
				if (e.data.size > 0) {
					chunks.push(e.data);
				}
			};

			mediaRecorder.start(100); // 100ms chunks for low latency
		},

		stop: () => {
			return new Promise<Blob>((resolve) => {
				if (!mediaRecorder || mediaRecorder.state === "inactive") {
					resolve(new Blob([], { type: "audio/wav" }));
					return;
				}

				mediaRecorder.onstop = () => {
					const blob = new Blob(chunks, {
						type: mediaRecorder?.mimeType ?? "audio/webm",
					});

					// Stop all tracks to release the microphone
					if (stream) {
						for (const track of stream.getTracks()) {
							track.stop();
						}
					}

					resolve(blob);
				};

				mediaRecorder.stop();
			});
		},

		getStream: () => stream,
	};
}

function getSupportedMimeType(): string {
	const types = [
		"audio/webm;codecs=opus",
		"audio/webm",
		"audio/ogg;codecs=opus",
		"audio/mp4",
	];
	for (const type of types) {
		if (MediaRecorder.isTypeSupported(type)) {
			return type;
		}
	}
	return "audio/webm";
}

/**
 * Convert an audio Blob to a Uint8Array for sending to the Rust backend.
 */
export async function blobToBytes(blob: Blob): Promise<number[]> {
	const buffer = await blob.arrayBuffer();
	return Array.from(new Uint8Array(buffer));
}

/**
 * Get audio amplitude level from an AnalyserNode (0-1 range).
 */
export function getAudioLevel(analyser: AnalyserNode): number {
	const dataArray = new Uint8Array(analyser.frequencyBinCount);
	analyser.getByteFrequencyData(dataArray);

	let sum = 0;
	for (let i = 0; i < dataArray.length; i++) {
		const val = (dataArray[i] ?? 0) / 255;
		sum += val * val;
	}
	return Math.min(1, Math.sqrt(sum / dataArray.length) * 3);
}
