import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

interface BudgetSummary {
	spent_usd: number;
	limit_usd: number;
	percentage: number;
}

export function useBudget() {
	const [spent, setSpent] = useState(0);
	const [limit, setLimit] = useState(15);

	const refresh = useCallback(async () => {
		try {
			const data = await invoke<BudgetSummary>("get_budget_summary");
			setSpent(data.spent_usd);
			setLimit(data.limit_usd);
		} catch {
			// Budget data not available yet
		}
	}, []);

	useEffect(() => {
		void refresh();
	}, [refresh]);

	return { spent, limit, refresh };
}
