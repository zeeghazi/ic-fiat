import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useAuth } from "@/hooks/useAuth";

function DepositForm() {
	const [depositAmount, setDepositAmount] = useState("");
	const [isProcessing, setIsProcessing] = useState(false);
	const [errorMessage, setErrorMessage] = useState("");

	const { backendActor, isAuthenticated } = useAuth();

	const handleDeposit = async () => {
		if (!backendActor || !isAuthenticated) {
			setErrorMessage("Please login first to make a deposit");
			return;
		}

		if (!depositAmount || parseFloat(depositAmount) <= 0) {
			setErrorMessage("Please enter a valid deposit amount");
			return;
		}

		const amountInCents = Math.round(parseFloat(depositAmount) * 100);

		setIsProcessing(true);
		setErrorMessage("");

		try {
			const result = await backendActor.create_session(
				BigInt(amountInCents)
			);

			if (result.includes("buy.stripe")) {
				window.location.href = result;
			} else {
				setErrorMessage("Failed to create payment link");
			}
		} catch (error) {
			console.log("Failed to create payment link", error);
			setErrorMessage("Failed to create payment link. Please try again.");
		} finally {
			setIsProcessing(false);
		}
	};

	const handlePresetAmount = (amount: number) => {
		setDepositAmount(amount.toString());
		setErrorMessage("");
	};

	if (!isAuthenticated) {
		return (
			<div className="flex flex-col items-center justify-center py-8 text-center">
				<p className="text-gray-600 mb-4">
					Please login to make a deposit
				</p>
				<p className="text-sm text-gray-500">
					You need to authenticate with Internet Identity to deposit
					funds
				</p>
			</div>
		);
	}

	return (
		<div className="flex flex-col gap-6">
			{errorMessage && (
				<div className="p-4 bg-red-50 border border-red-200 rounded-lg">
					<p className="text-red-800 font-medium">
						❌ {errorMessage}
					</p>
				</div>
			)}

			{/* Preset Amount Buttons */}
			<div className="space-y-3">
				<div className="text-sm text-gray-600 font-medium">
					Quick Deposit
				</div>
				<div className="grid grid-cols-2 gap-3">
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(5)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-blue-400 hover:bg-blue-50"
						disabled={isProcessing}
					>
						$5
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(10)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-blue-400 hover:bg-blue-50"
						disabled={isProcessing}
					>
						$10
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(20)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-blue-400 hover:bg-blue-50"
						disabled={isProcessing}
					>
						$20
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(50)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-blue-400 hover:bg-blue-50"
						disabled={isProcessing}
					>
						$50
					</Button>
				</div>
			</div>

			{/* Custom Amount Input */}
			<div>
				<div className="text-sm text-gray-600 font-medium mb-3">
					Custom Amount
				</div>
				<div className="relative">
					<div className="absolute left-3 top-1/2 transform -translate-y-1/2 text-gray-500 font-medium text-xl">
						$
					</div>
					<Input
						type="number"
						value={depositAmount}
						onChange={(e) => setDepositAmount(e.target.value)}
						placeholder="0"
						min="1"
						step="1"
						className="font-medium py-6 pl-8 pr-16 bg-white border border-gray-200 rounded-xl shadow-sm text-xl"
						disabled={isProcessing}
					/>
					<div className="absolute right-3 top-1/2 transform -translate-y-1/2 text-gray-500 font-medium">
						USD
					</div>
				</div>
			</div>

			{/* Action Button */}
			<div className="flex flex-col gap-2">
				<Button
					onClick={handleDeposit}
					className="w-full text-lg py-6 bg-blue-600 hover:bg-blue-700"
					disabled={
						!depositAmount ||
						parseFloat(depositAmount) <= 0 ||
						isProcessing
					}
				>
					{isProcessing
						? "Creating Payment Link..."
						: `Proceed to checkout - $${depositAmount || "0"}`}
				</Button>
				<div className="text-center text-sm text-gray-500">
					You will be redirected to Stripe checkout to complete
					payment
				</div>
			</div>
		</div>
	);
}

export function DepositTab() {
	return <DepositForm />;
}

// Keep BuyTab as an alias for backward compatibility
export const BuyTab = DepositTab;
