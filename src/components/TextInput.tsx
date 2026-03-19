import { useCallback, useState } from "react";

interface TextInputProps {
	onSend: (text: string) => void;
	placeholder?: string;
}

function TextInput({
	onSend,
	placeholder = "Type a message...",
}: TextInputProps) {
	const [text, setText] = useState("");

	const handleSubmit = useCallback(
		(e: React.FormEvent) => {
			e.preventDefault();
			const trimmed = text.trim();
			if (trimmed) {
				onSend(trimmed);
				setText("");
			}
		},
		[text, onSend],
	);

	return (
		<form onSubmit={handleSubmit} className="flex w-full gap-2">
			<input
				type="text"
				value={text}
				onChange={(e) => setText(e.target.value)}
				placeholder={placeholder}
				aria-label="Message input"
				className="flex-1 rounded-lg border border-gray-700 bg-gray-800 px-3 py-2 text-sm text-gray-100 placeholder-gray-500 outline-none focus:border-blue-500"
			/>
			<button
				type="submit"
				aria-label="Send message"
				className="rounded-lg bg-blue-600 px-3 py-2 text-sm font-medium text-white transition-colors hover:bg-blue-700 disabled:opacity-50"
				disabled={!text.trim()}
			>
				Send
			</button>
		</form>
	);
}

export default TextInput;
