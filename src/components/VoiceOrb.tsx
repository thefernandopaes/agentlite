export type OrbState = "idle" | "listening" | "thinking" | "speaking" | "error";

interface VoiceOrbProps {
	state: OrbState;
	size: "small" | "large";
	audioLevel: number;
	onClick?: () => void;
}

const stateColors: Record<OrbState, string> = {
	idle: "from-blue-500 to-blue-600",
	listening: "from-green-400 to-emerald-600",
	thinking: "from-purple-400 to-purple-600",
	speaking: "from-cyan-400 to-cyan-600",
	error: "from-red-400 to-red-600",
};

const stateGlow: Record<OrbState, string> = {
	idle: "shadow-blue-500/30",
	listening: "shadow-green-500/50",
	thinking: "shadow-purple-500/40",
	speaking: "shadow-cyan-500/40",
	error: "shadow-red-500/40",
};

function VoiceOrb({ state, size, audioLevel, onClick }: VoiceOrbProps) {
	const isLarge = size === "large";
	const dimension = isLarge ? "h-28 w-28" : "h-16 w-16";
	const glowDimension = isLarge ? "h-36 w-36" : "h-24 w-24";

	// Audio-reactive scale for listening state
	const scale = state === "listening" ? 1 + audioLevel * 0.2 : 1;

	const orbAnimation =
		state === "idle"
			? "animate-orb-idle"
			: state === "listening"
				? "animate-orb-listening"
				: state === "thinking"
					? "animate-orb-thinking"
					: state === "error"
						? "animate-orb-error"
						: "";

	return (
		<div className="relative flex items-center justify-center">
			{/* Speaking: wave rings */}
			{state === "speaking" && isLarge && (
				<>
					<div
						className={`absolute rounded-full border-2 border-cyan-400/30 ${glowDimension} animate-orb-wave-1`}
					/>
					<div
						className={`absolute rounded-full border-2 border-cyan-400/20 ${glowDimension} animate-orb-wave-2`}
					/>
					<div
						className={`absolute rounded-full border-2 border-cyan-400/10 ${glowDimension} animate-orb-wave-3`}
					/>
				</>
			)}

			{/* Thinking: rotating ring */}
			{state === "thinking" && isLarge && (
				<div
					className={`absolute rounded-full border-2 border-transparent border-t-purple-400 border-r-purple-400/50 ${glowDimension} animate-orb-think-ring`}
				/>
			)}

			{/* Outer glow */}
			<div
				className={`absolute rounded-full bg-gradient-to-br opacity-20 blur-xl transition-all duration-300 ${stateColors[state]} ${glowDimension}`}
				style={{
					transform: `scale(${state === "listening" ? 1 + audioLevel * 0.3 : 1})`,
				}}
			/>

			{/* Main orb */}
			<button
				type="button"
				onClick={onClick}
				disabled={!onClick}
				className={`relative rounded-full bg-gradient-to-br shadow-lg ${dimension} ${stateColors[state]} ${stateGlow[state]} ${orbAnimation} flex cursor-pointer items-center justify-center border-none outline-none transition-transform duration-150 disabled:cursor-default`}
				style={{
					transform: state === "listening" ? `scale(${scale})` : undefined,
				}}
				aria-label={`Voice assistant is ${state}`}
			>
				{/* Inner highlight */}
				<div className="absolute inset-2 rounded-full bg-white/10" />

				{/* State icon */}
				<span
					className={`relative text-white/90 ${isLarge ? "text-3xl" : "text-lg"}`}
				>
					{state === "idle" && "🎤"}
					{state === "listening" && "🎤"}
					{state === "thinking" && "💭"}
					{state === "speaking" && "🔊"}
					{state === "error" && "⚠"}
				</span>
			</button>
		</div>
	);
}

export default VoiceOrb;
