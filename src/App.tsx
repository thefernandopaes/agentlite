import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useEffect, useState } from "react";
import Onboarding from "./pages/Onboarding";
import { useSettingsStore } from "./stores/settings";
import FloatingOrb from "./windows/FloatingOrb";
import MainWindow from "./windows/MainWindow";

function App() {
	const [windowLabel, setWindowLabel] = useState<string>("main");
	const loadSettings = useSettingsStore((s) => s.loadSettings);
	const loaded = useSettingsStore((s) => s.loaded);
	const onboardingComplete = useSettingsStore((s) => s.onboardingComplete);

	useEffect(() => {
		const label = getCurrentWebviewWindow().label;
		setWindowLabel(label);
		void loadSettings();
	}, [loadSettings]);

	// Wait for settings to load before rendering
	if (!loaded) {
		return (
			<div className="flex h-screen items-center justify-center bg-gray-950">
				<div className="h-8 w-8 animate-spin rounded-full border-2 border-blue-500 border-t-transparent" />
			</div>
		);
	}

	if (windowLabel === "floating") {
		return <FloatingOrb />;
	}

	// Show onboarding on first launch
	if (!onboardingComplete) {
		return <Onboarding />;
	}

	return <MainWindow />;
}

export default App;
