import { create } from "zustand";

type WindowMode = "floating" | "main";

interface WindowState {
	mode: WindowMode;
	setMode: (mode: WindowMode) => void;
}

export const useWindowStore = create<WindowState>((set) => ({
	mode: "main",
	setMode: (mode) => set({ mode }),
}));
