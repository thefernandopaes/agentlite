import { invoke } from "@tauri-apps/api/core";

interface FrontendResponse {
	type: "Text" | "ToolResult" | "PendingAction";
	content?: string;
	tool_name?: string;
	description?: string;
}

export async function sendMessage(message: string): Promise<FrontendResponse> {
	return invoke<FrontendResponse>("send_message", { message });
}

export async function approveAction(): Promise<FrontendResponse> {
	return invoke<FrontendResponse>("approve_action");
}

export async function denyAction(): Promise<string> {
	return invoke<string>("deny_action");
}

export async function clearHistory(): Promise<void> {
	return invoke("clear_history");
}

export async function showFloatingOrb(): Promise<void> {
	return invoke("show_floating_orb");
}

export async function hideFloatingOrb(): Promise<void> {
	return invoke("hide_floating_orb");
}

export async function showMainWindow(): Promise<void> {
	return invoke("show_main_window");
}

export async function toggleFloatingOrb(): Promise<void> {
	return invoke("toggle_floating_orb");
}
