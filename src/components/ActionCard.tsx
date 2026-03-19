interface ActionCardProps {
	description: string;
	toolName: string;
	onApprove: () => void;
	onDeny: () => void;
	compact?: boolean;
}

function ActionCard({
	description,
	toolName,
	onApprove,
	onDeny,
	compact = false,
}: ActionCardProps) {
	return (
		<div
			className={`w-full rounded-xl border border-amber-500/30 bg-amber-950/30 ${compact ? "p-3" : "p-4"}`}
		>
			<div className="mb-2 flex items-center gap-2">
				<span className="text-amber-400">⚡</span>
				<span
					className={`font-medium text-amber-200 ${compact ? "text-xs" : "text-sm"}`}
				>
					{toolName}
				</span>
			</div>
			<p className={`mb-3 text-gray-300 ${compact ? "text-xs" : "text-sm"}`}>
				{description}
			</p>
			<div className="flex gap-2">
				<button
					type="button"
					onClick={onApprove}
					aria-label="Approve action"
					className={`rounded-lg bg-green-600 font-medium text-white transition-colors hover:bg-green-700 ${compact ? "px-3 py-1 text-xs" : "px-4 py-1.5 text-sm"}`}
				>
					Yes, do it
				</button>
				<button
					type="button"
					onClick={onDeny}
					aria-label="Cancel action"
					className={`rounded-lg bg-gray-700 font-medium text-gray-300 transition-colors hover:bg-gray-600 ${compact ? "px-3 py-1 text-xs" : "px-4 py-1.5 text-sm"}`}
				>
					Cancel
				</button>
			</div>
			<p className="mt-2 text-xs text-gray-500">
				Say &quot;yes&quot; or &quot;no&quot;
			</p>
		</div>
	);
}

export default ActionCard;
