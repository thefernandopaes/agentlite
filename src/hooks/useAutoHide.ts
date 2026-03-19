import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useCallback, useEffect, useRef } from "react";
import { useSettingsStore } from "../stores/settings";

/**
 * Auto-hide the floating window after a period of inactivity.
 * Resets on any user interaction (speech, typing, mouse).
 */
export function useAutoHide(enabled: boolean) {
	const autoHideSeconds = useSettingsStore((s) => s.autoHideSeconds);
	const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

	const clearTimer = useCallback(() => {
		if (timerRef.current) {
			clearTimeout(timerRef.current);
			timerRef.current = null;
		}
	}, []);

	const resetTimer = useCallback(() => {
		clearTimer();
		if (!enabled || autoHideSeconds === 0) return;

		timerRef.current = setTimeout(() => {
			const win = getCurrentWebviewWindow();
			void win.hide();
		}, autoHideSeconds * 1000);
	}, [enabled, autoHideSeconds, clearTimer]);

	// Reset on user activity
	useEffect(() => {
		if (!enabled) return;

		const reset = () => resetTimer();
		window.addEventListener("keydown", reset);
		window.addEventListener("mousedown", reset);
		window.addEventListener("mousemove", reset);

		return () => {
			window.removeEventListener("keydown", reset);
			window.removeEventListener("mousedown", reset);
			window.removeEventListener("mousemove", reset);
			clearTimer();
		};
	}, [enabled, resetTimer, clearTimer]);

	return { resetTimer, clearTimer };
}
