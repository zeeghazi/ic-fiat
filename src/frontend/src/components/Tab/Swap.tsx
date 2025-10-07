import { ArrowUpDown } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
	Select,
	SelectContent,
	SelectItem,
	SelectTrigger,
	SelectValue,
} from "@/components/ui/select";

export function SwapTab() {
	const [sellAmount, setSellAmount] = useState("");
	const [buyAmount, setBuyAmount] = useState("");
	const [sellToken, setSellToken] = useState("ETH");
	const [buyToken, setBuyToken] = useState("SOL");

	const handleSwap = () => {
		console.log("Swap coins:", {
			sellAmount,
			sellToken,
			buyAmount,
			buyToken,
		});
	};

	const handleSwapTokens = () => {
		const tempToken = sellToken;
		const tempAmount = sellAmount;
		setSellToken(buyToken);
		setBuyToken(tempToken);
		setSellAmount(buyAmount);
		setBuyAmount(tempAmount);
	};

	return (
		<div className="space-y-4 mt-0">
			{/* From Token Input */}
			<div className="relative">
				<Input
					value={sellAmount}
					onChange={(e) => setSellAmount(e.target.value)}
					placeholder="0"
					className="font-medium py-6 pr-28 bg-white border border-gray-200 rounded-xl shadow-sm"
				/>
				<div className="absolute right-3 top-1/2 transform -translate-y-1/2">
					<Select value={sellToken} onValueChange={setSellToken}>
						<SelectTrigger className="w-auto border-none bg-blue-100 rounded-full px-3 py-2 shadow-none">
							<div className="flex items-center gap-2">
								<div className="w-6 h-6 bg-blue-500 rounded-full flex items-center justify-center text-white text-xs">
									⟐
								</div>
								<SelectValue />
							</div>
						</SelectTrigger>
						<SelectContent>
							<SelectItem value="ETH">ETH</SelectItem>
							<SelectItem value="BTC">BTC</SelectItem>
							<SelectItem value="USDC">USDC</SelectItem>
							<SelectItem value="SOL">SOL</SelectItem>
						</SelectContent>
					</Select>
				</div>
			</div>

			{/* Swap Button */}
			<div className="flex justify-center">
				<Button
					onClick={handleSwapTokens}
					variant="outline"
					size="sm"
					className="rounded-full w-12 h-12 p-0 border-gray-200"
				>
					<ArrowUpDown className="w-4 h-4" />
				</Button>
			</div>

			{/* To Token Input */}
			<div className="relative">
				<Input
					value={buyAmount}
					onChange={(e) => setBuyAmount(e.target.value)}
					placeholder="0"
					className="font-medium py-6 pr-28 bg-white border border-gray-200 rounded-xl shadow-sm"
				/>
				<div className="absolute right-3 top-1/2 transform -translate-y-1/2">
					<Select value={buyToken} onValueChange={setBuyToken}>
						<SelectTrigger className="w-auto border-none bg-purple-100 rounded-full px-3 py-2 shadow-none">
							<div className="flex items-center gap-2">
								<div className="w-6 h-6 bg-purple-500 rounded-full flex items-center justify-center text-white text-xs">
									≡
								</div>
								<SelectValue />
							</div>
						</SelectTrigger>
						<SelectContent>
							<SelectItem value="SOL">SOL</SelectItem>
							<SelectItem value="ETH">ETH</SelectItem>
							<SelectItem value="BTC">BTC</SelectItem>
							<SelectItem value="USDC">USDC</SelectItem>
						</SelectContent>
					</Select>
				</div>
			</div>

			{/* Conversion Rate */}
			<div className="text-center text-sm text-gray-500 py-2">
				1 ETH = 4,283.60 SOL
			</div>

			{/* Action Button */}
			<Button onClick={handleSwap} className="w-full text-lg">
				Swap
			</Button>
		</div>
	);
}
