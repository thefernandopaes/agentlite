interface BudgetMeterProps {
	spent: number;
	limit: number;
	compact?: boolean;
}

function BudgetMeter({ spent, limit, compact = false }: BudgetMeterProps) {
	const percentage = limit > 0 ? Math.min(1, spent / limit) : 0;
	const pct = Math.round(percentage * 100);

	let barColor = "bg-blue-500";
	let textColor = "text-blue-400";
	if (percentage >= 0.9) {
		barColor = "bg-red-500";
		textColor = "text-red-400";
	} else if (percentage >= 0.75) {
		barColor = "bg-amber-500";
		textColor = "text-amber-400";
	} else if (percentage >= 0.5) {
		barColor = "bg-yellow-500";
		textColor = "text-yellow-400";
	}

	if (compact) {
		return (
			<div className="flex items-center gap-2">
				<div className="h-1.5 w-16 rounded-full bg-gray-800">
					<div
						className={`h-1.5 rounded-full transition-all ${barColor}`}
						style={{ width: `${pct}%` }}
					/>
				</div>
				<span className={`text-xs ${textColor}`}>
					${spent.toFixed(2)}/${limit.toFixed(0)}
				</span>
			</div>
		);
	}

	return (
		<div className="w-full">
			<div className="mb-1 flex items-baseline justify-between">
				<span className="text-sm text-gray-400">Weekly Budget</span>
				<span className={`text-xs ${textColor}`}>{pct}%</span>
			</div>
			<div className="mb-2 flex items-baseline gap-2">
				<span className="text-2xl font-bold text-gray-100">
					${spent.toFixed(2)}
				</span>
				<span className="text-sm text-gray-500">/ ${limit.toFixed(2)}</span>
			</div>
			<div className="h-2 w-full rounded-full bg-gray-800">
				<div
					className={`h-2 rounded-full transition-all duration-500 ${barColor}`}
					style={{ width: `${pct}%` }}
				/>
			</div>
		</div>
	);
}

export default BudgetMeter;
