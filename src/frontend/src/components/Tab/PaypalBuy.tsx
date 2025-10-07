import { PayPalButtons, PayPalScriptProvider } from "@paypal/react-paypal-js";
import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useAuth } from "@/hooks/useAuth";

function PaypalDepositForm() {
	const [depositAmount, setDepositAmount] = useState("");
	const [errorMessage, setErrorMessage] = useState("");

	const { principal, isAuthenticated } = useAuth();

	const finalAmount = parseFloat(depositAmount) || 0;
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
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-yellow-400 hover:bg-yellow-50"
					>
						$5
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(10)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-yellow-400 hover:bg-yellow-50"
					>
						$10
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(20)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-yellow-400 hover:bg-yellow-50"
					>
						$20
					</Button>
					<Button
						variant="outline"
						onClick={() => handlePresetAmount(50)}
						className="py-6 text-lg font-semibold bg-white border-2 border-gray-200 hover:border-yellow-400 hover:bg-yellow-50"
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
					/>
					<div className="absolute right-3 top-1/2 transform -translate-y-1/2 text-gray-500 font-medium">
						USD
					</div>
				</div>
			</div>

			{/* PayPal Button Container */}
			{finalAmount > 0 && (
				<div className="flex flex-col gap-2">
					<div className="text-center text-sm text-gray-600 mb-2">
						Amount: ${finalAmount.toFixed(2)}
					</div>
					<PayPalScriptProvider
						options={{
							clientId: "sb",
							currency: "USD",
							intent: "capture",
						}}
					>
						<PayPalButtons
							style={{
								layout: "vertical",
								color: "blue",
								shape: "rect",
								label: "paypal",
								height: 40,
							}}
							forceReRender={[finalAmount]}
							createOrder={(data, actions) => {
								console.log(
									"Creating PayPal order for amount:",
									finalAmount
								);
								console.log(
									"User principal:",
									principal?.toText()
								);

								return actions.order
									.create({
										intent: "CAPTURE",
										purchase_units: [
											{
												amount: {
													value: finalAmount.toFixed(
														2
													),
													currency_code: "USD",
												},
												custom_id: principal?.toText(),
												description: `Account deposit - $${finalAmount}`,
											},
										],
									})
									.catch((error) => {
										console.error(
											"Failed to create PayPal order:",
											error
										);
										setErrorMessage(
											"Failed to create PayPal order. Please try again."
										);
										throw error;
									});
							}}
							onApprove={async (data, actions) => {
								try {
									console.log(
										"PayPal payment approved:",
										data
									);
									// PayPal handles the capture automatically
									// Webhook will handle balance update
									alert(
										`Payment successful! Order ID: ${data.orderID}`
									);
									setDepositAmount("");
								} catch (error) {
									console.error(
										"PayPal approval error:",
										error
									);
									setErrorMessage(
										"Payment approval failed. Please try again."
									);
								}
							}}
							onError={(err) => {
								console.error("PayPal error:", err);
								setErrorMessage(
									`PayPal error: ${
										err.message || "Unknown error"
									}`
								);
							}}
							onCancel={() => {
								setErrorMessage("PayPal payment cancelled");
							}}
						/>
					</PayPalScriptProvider>

					<div className="text-center text-sm text-gray-500">
						Complete your payment with PayPal
					</div>
				</div>
			)}

			{/* Show deposit prompt when no amount selected */}
			{finalAmount <= 0 && (
				<div className="flex flex-col gap-2">
					<div className="w-full py-6 text-center border-2 border-dashed border-gray-300 rounded-xl text-gray-500">
						Enter an amount above to see PayPal payment option
					</div>
				</div>
			)}
		</div>
	);
}

export function PaypalDepositTab() {
	return <PaypalDepositForm />;
}

// Keep PaypalBuyTab as an alias for backward compatibility
export const PaypalBuyTab = PaypalDepositTab;
