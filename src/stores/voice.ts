import { create } from "zustand";

type VoiceState = "idle" | "listening" | "thinking" | "speaking" | "error";

interface VoiceStore {
	state: VoiceState;
	transcript: string;
	audioLevel: number;
	setState: (state: VoiceState) => void;
	setTranscript: (transcript: string) => void;
	setAudioLevel: (level: number) => void;
}

export const useVoiceStore = create<VoiceStore>((set) => ({
	state: "idle",
	transcript: "",
	audioLevel: 0,
	setState: (state) => set({ state }),
	setTranscript: (transcript) => set({ transcript }),
	setAudioLevel: (audioLevel) => set({ audioLevel }),
}));
