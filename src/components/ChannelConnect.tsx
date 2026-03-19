import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";

interface Channel {
	id: string;
	channel_type: string;
	name: string;
	enabled: boolean;
}

interface ChannelMessage {
	channel_id: string;
	channel_type: string;
	sender: string;
	content: string;
}

function ChannelConnect() {
	const [channels, setChannels] = useState<Channel[]>([]);
	const [telegramToken, setTelegramToken] = useState("");
	const [connecting, setConnecting] = useState(false);
	const [error, setError] = useState<string | null>(null);
	const [recentMessages, setRecentMessages] = useState<ChannelMessage[]>([]);

	const loadChannels = useCallback(async () => {
		try {
			const data = await invoke<Channel[]>("get_channels");
			setChannels(data);
		} catch {
			// ignore
		}
	}, []);

	useEffect(() => {
		void loadChannels();
	}, [loadChannels]);

	// Listen for incoming channel messages
	useEffect(() => {
		let unlisten: (() => void) | undefined;
		void listen<ChannelMessage>("channel:message", (event) => {
			setRecentMessages((prev) => [event.payload, ...prev].slice(0, 10));
		}).then((fn) => {
			unlisten = fn;
		});
		return () => unlisten?.();
	}, []);

	const connectTelegram = useCallback(async () => {
		if (!telegramToken.trim()) return;
		setConnecting(true);
		setError(null);
		try {
			await invoke("connect_telegram", { token: telegramToken.trim() });
			setTelegramToken("");
			void loadChannels();
		} catch (e) {
			setError(typeof e === "string" ? e : "Failed to connect Telegram bot.");
		}
		setConnecting(false);
	}, [telegramToken, loadChannels]);

	const disconnectChannel = useCallback(
		async (channelId: string) => {
			try {
				await invoke("disconnect_channel", { channelId });
				void loadChannels();
			} catch {
				// ignore
			}
		},
		[loadChannels],
	);

	return (
		<div className="space-y-4">
			{/* Connected channels */}
			{channels.length > 0 && (
				<div className="space-y-2">
					<p className="text-xs font-medium text-gray-400">Connected</p>
					{channels.map((ch) => (
						<div
							key={ch.id}
							className="flex items-center justify-between rounded-lg bg-gray-800/50 px-3 py-2"
						>
							<div className="flex items-center gap-2">
								<span>{ch.channel_type === "telegram" ? "📱" : "💬"}</span>
								<span className="text-sm text-gray-200">{ch.name}</span>
								<span className="text-xs text-gray-500">
									({ch.channel_type})
								</span>
							</div>
							<button
								type="button"
								onClick={() => void disconnectChannel(ch.id)}
								className="text-xs text-red-400 hover:text-red-300"
							>
								Disconnect
							</button>
						</div>
					))}
				</div>
			)}

			{/* Connect Telegram */}
			<div>
				<p className="mb-2 text-xs font-medium text-gray-400">
					Connect Telegram Bot
				</p>
				<div className="flex gap-2">
					<input
						type="password"
						value={telegramToken}
						onChange={(e) => setTelegramToken(e.target.value)}
						placeholder="Paste your Telegram bot token"
						aria-label="Telegram bot token"
						className="flex-1 rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100 placeholder-gray-500 outline-none focus:border-blue-500"
					/>
					<button
						type="button"
						onClick={() => void connectTelegram()}
						disabled={connecting || !telegramToken.trim()}
						className="rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white hover:bg-blue-700 disabled:opacity-50"
					>
						{connecting ? "..." : "Connect"}
					</button>
				</div>
				<p className="mt-1 text-xs text-gray-600">
					Create a bot with @BotFather on Telegram, then paste the token here.
				</p>
			</div>

			{/* WhatsApp placeholder */}
			<div>
				<p className="mb-2 text-xs font-medium text-gray-400">
					Connect WhatsApp
				</p>
				<div className="rounded-lg border border-gray-800 bg-gray-900/50 p-3 text-center">
					<p className="text-xs text-gray-500">
						WhatsApp integration coming soon. Requires the whatsapp-bridge
						sidecar.
					</p>
				</div>
			</div>

			{error && (
				<div className="rounded-lg bg-red-900/30 p-2.5 text-xs text-red-300">
					{error}
				</div>
			)}

			{/* Recent channel messages */}
			{recentMessages.length > 0 && (
				<div>
					<p className="mb-2 text-xs font-medium text-gray-400">
						Recent Messages
					</p>
					<div className="space-y-1">
						{recentMessages.map((msg) => (
							<div
								key={`${msg.channel_id}-${msg.sender}-${msg.content.slice(0, 20)}`}
								className="rounded-lg bg-gray-800/30 px-3 py-1.5 text-xs"
							>
								<span className="font-medium text-gray-300">{msg.sender}</span>
								<span className="text-gray-500"> ({msg.channel_type}): </span>
								<span className="text-gray-400">{msg.content}</span>
							</div>
						))}
					</div>
				</div>
			)}
		</div>
	);
}

export default ChannelConnect;
