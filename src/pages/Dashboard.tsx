import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import BudgetMeter from "../components/BudgetMeter";

interface BudgetEntry {
	id: string;
	tokens_input: number;
	tokens_output: number;
	cost_usd: number;
	model: string;
	timestamp: number;
}

interface BudgetSummary {
	spent_usd: number;
	limit_usd: number;
	percentage: number;
	recent_entries: BudgetEntry[];
}

function Dashboard() {
	const [summary, setSummary] = useState<BudgetSummary | null>(null);

	const loadBudget = useCallback(async () => {
		try {
			const data = await invoke<BudgetSummary>("get_budget_summary");
			setSummary(data);
		} catch {
			// Budget data not available
		}
	}, []);

	useEffect(() => {
		void loadBudget();
		// Refresh every 30 seconds
		const interval = setInterval(() => void loadBudget(), 30000);
		return () => clearInterval(interval);
	}, [loadBudget]);

	const spent = summary?.spent_usd ?? 0;
	const limit = summary?.limit_usd ?? 15;
	const entries = summary?.recent_entries ?? [];

	// Aggregate by model
	const byModel: Record<string, { cost: number; calls: number }> = {};
	for (const e of entries) {
		const model = e.model || "unknown";
		const existing = byModel[model] ?? { cost: 0, calls: 0 };
		existing.cost += e.cost_usd;
		existing.calls += 1;
		byModel[model] = existing;
	}

	return (
		<div className="h-full overflow-y-auto p-6">
			<h1 className="mb-6 text-lg font-semibold text-gray-100">Dashboard</h1>

			<div className="max-w-lg space-y-6">
				{/* Budget overview */}
				<div className="rounded-xl border border-gray-800 bg-gray-900 p-6">
					<BudgetMeter spent={spent} limit={limit} />
				</div>

				{/* Model breakdown */}
				{Object.keys(byModel).length > 0 && (
					<div className="rounded-xl border border-gray-800 bg-gray-900 p-6">
						<h2 className="mb-3 text-sm font-medium text-gray-400">
							Cost by Model
						</h2>
						<div className="space-y-2">
							{Object.entries(byModel).map(([model, data]) => (
								<div key={model} className="flex items-center justify-between">
									<div>
										<span className="text-sm text-gray-200">{model}</span>
										<span className="ml-2 text-xs text-gray-500">
											{data.calls} call{data.calls !== 1 ? "s" : ""}
										</span>
									</div>
									<span className="text-sm font-medium text-gray-300">
										${data.cost.toFixed(4)}
									</span>
								</div>
							))}
						</div>
					</div>
				)}

				{/* Recent activity */}
				<div className="rounded-xl border border-gray-800 bg-gray-900 p-6">
					<h2 className="mb-3 text-sm font-medium text-gray-400">
						Recent Activity
					</h2>
					{entries.length === 0 ? (
						<p className="text-sm text-gray-500">
							No conversations yet. Press Alt+Space to get started!
						</p>
					) : (
						<div className="space-y-2">
							{entries.slice(0, 10).map((entry) => (
								<div
									key={entry.id}
									className="flex items-center justify-between text-xs"
								>
									<div className="text-gray-400">
										<span className="text-gray-300">{entry.model}</span>
										{" — "}
										{entry.tokens_input + entry.tokens_output} tokens
									</div>
									<div className="flex items-center gap-3">
										<span className="text-gray-500">
											{formatTimestamp(entry.timestamp)}
										</span>
										<span className="font-medium text-gray-300">
											${entry.cost_usd.toFixed(4)}
										</span>
									</div>
								</div>
							))}
						</div>
					)}
				</div>
			</div>
		</div>
	);
}

function formatTimestamp(ts: number): string {
	const d = new Date(ts * 1000);
	return d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
}

export default Dashboard;
