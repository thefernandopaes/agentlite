import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";

export interface Message {
	id: string;
	role: "user" | "assistant";
	content: string;
	timestamp: number;
	toolName?: string;
	isPending?: boolean;
}

export interface PendingAction {
	description: string;
	toolName: string;
}

interface FrontendResponse {
	type: "Text" | "ToolResult" | "PendingAction";
	content?: string;
	tool_name?: string;
	description?: string;
}

interface AgentState {
	messages: Message[];
	isLoading: boolean;
	pendingAction: PendingAction | null;
	sendMessage: (text: string) => Promise<void>;
	approveAction: () => Promise<void>;
	denyAction: () => Promise<void>;
	clearMessages: () => void;
}

export const useAgentStore = create<AgentState>((set, get) => ({
	messages: [],
	isLoading: false,
	pendingAction: null,

	sendMessage: async (text: string) => {
		const userMessage: Message = {
			id: crypto.randomUUID(),
			role: "user",
			content: text,
			timestamp: Date.now(),
		};

		set((state) => ({
			messages: [...state.messages, userMessage],
			isLoading: true,
			pendingAction: null,
		}));

		try {
			const response = await invoke<FrontendResponse>("send_message", {
				message: text,
			});

			if (response.type === "Text") {
				const msg: Message = {
					id: crypto.randomUUID(),
					role: "assistant",
					content: response.content ?? "",
					timestamp: Date.now(),
				};
				set((state) => ({
					messages: [...state.messages, msg],
					isLoading: false,
				}));
			} else if (response.type === "ToolResult") {
				const msg: Message = {
					id: crypto.randomUUID(),
					role: "assistant",
					content: response.content ?? "",
					timestamp: Date.now(),
					toolName: response.tool_name,
				};
				set((state) => ({
					messages: [...state.messages, msg],
					isLoading: false,
				}));
			} else if (response.type === "PendingAction") {
				const msg: Message = {
					id: crypto.randomUUID(),
					role: "assistant",
					content: `${response.description ?? "Action requested"}. Should I proceed?`,
					timestamp: Date.now(),
					toolName: response.tool_name,
					isPending: true,
				};
				set((state) => ({
					messages: [...state.messages, msg],
					isLoading: false,
					pendingAction: {
						description: response.description ?? "",
						toolName: response.tool_name ?? "",
					},
				}));
			}
		} catch (error) {
			const errorMessage: Message = {
				id: crypto.randomUUID(),
				role: "assistant",
				content:
					typeof error === "string"
						? error
						: "Something went wrong. Please try again.",
				timestamp: Date.now(),
			};
			set((state) => ({
				messages: [...state.messages, errorMessage],
				isLoading: false,
			}));
		}
	},

	approveAction: async () => {
		const { pendingAction } = get();
		if (!pendingAction) return;

		set({ isLoading: true, pendingAction: null });

		try {
			const response = await invoke<FrontendResponse>("approve_action");
			const msg: Message = {
				id: crypto.randomUUID(),
				role: "assistant",
				content: response.content ?? "Done!",
				timestamp: Date.now(),
				toolName: response.tool_name,
			};
			set((state) => ({
				messages: [...state.messages, msg],
				isLoading: false,
			}));
		} catch (error) {
			const msg: Message = {
				id: crypto.randomUUID(),
				role: "assistant",
				content:
					typeof error === "string"
						? error
						: "Action failed. Please try again.",
				timestamp: Date.now(),
			};
			set((state) => ({
				messages: [...state.messages, msg],
				isLoading: false,
			}));
		}
	},

	denyAction: async () => {
		set({ pendingAction: null });
		try {
			await invoke<string>("deny_action");
		} catch {
			// Ignore errors on deny
		}
		const msg: Message = {
			id: crypto.randomUUID(),
			role: "assistant",
			content: "Okay, cancelled.",
			timestamp: Date.now(),
		};
		set((state) => ({
			messages: [...state.messages, msg],
		}));
	},

	clearMessages: () => set({ messages: [], pendingAction: null }),
}));
