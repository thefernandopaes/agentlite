import { useState } from "react";
import Chat from "../pages/Chat";
import Dashboard from "../pages/Dashboard";
import Settings from "../pages/Settings";

type Page = "chat" | "dashboard" | "settings";

function MainWindow() {
	const [activePage, setActivePage] = useState<Page>("chat");

	return (
		<div className="flex h-screen bg-gray-950 text-gray-100">
			{/* Sidebar */}
			<nav className="flex w-14 flex-col items-center gap-2 border-r border-gray-800 bg-gray-900 py-4">
				<SidebarButton
					label="Chat"
					icon="💬"
					active={activePage === "chat"}
					onClick={() => setActivePage("chat")}
				/>
				<SidebarButton
					label="Dashboard"
					icon="📊"
					active={activePage === "dashboard"}
					onClick={() => setActivePage("dashboard")}
				/>
				<SidebarButton
					label="Settings"
					icon="⚙"
					active={activePage === "settings"}
					onClick={() => setActivePage("settings")}
				/>
			</nav>

			{/* Main content */}
			<main className="flex-1 overflow-hidden">
				{activePage === "chat" && <Chat />}
				{activePage === "dashboard" && <Dashboard />}
				{activePage === "settings" && <Settings />}
			</main>
		</div>
	);
}

function SidebarButton({
	label,
	icon,
	active,
	onClick,
}: {
	label: string;
	icon: string;
	active: boolean;
	onClick: () => void;
}) {
	return (
		<button
			type="button"
			onClick={onClick}
			aria-label={label}
			title={label}
			className={`flex h-10 w-10 items-center justify-center rounded-lg text-lg transition-colors ${
				active
					? "bg-blue-600 text-white"
					: "text-gray-400 hover:bg-gray-800 hover:text-gray-200"
			}`}
		>
			{icon}
		</button>
	);
}

export default MainWindow;
