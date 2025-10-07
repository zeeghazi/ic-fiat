import { useEffect } from "react";
import toast, { Toaster } from "react-hot-toast";
import { Header } from "@/components/Header";
import { BuyTab, SendTab, SwapTab } from "@/components/Tab";
import { PaypalBuyTab } from "@/components/Tab/PaypalBuy";
import { Card, CardContent } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

function App() {
	useEffect(() => {
		const urlParams = new URLSearchParams(window.location.search);
		const success = urlParams.get("success");
		const error = urlParams.get("error");

		if (success !== null) {
			toast.success("Topup was successful!", {
				duration: 5000,
			});

			// Clean up URL parameters
			const newUrl = new URL(window.location.href);
			newUrl.searchParams.delete("success");
			window.history.replaceState({}, "", newUrl.toString());
		}

		if (error !== null) {
			toast.error("Topup failed!", {
				duration: 5000,
			});

			// Clean up URL parameters
			const newUrl = new URL(window.location.href);
			newUrl.searchParams.delete("error");
			window.history.replaceState({}, "", newUrl.toString());
		}
	}, []);
	return (
		<div className="min-h-screen bg-[#D4C4B0] relative">
			<Toaster position="top-left" />
			<Header />

			<div className="flex items-center justify-center min-h-screen p-4">
				<Card className="w-full max-w-md shadow-lg">
					<CardContent className="px-6">
						<Tabs defaultValue="swap" className="w-full">
							<div className="flex justify-center mb-8">
								<TabsList className="bg-gray-100 rounded-full p-1 flex">
									<TabsTrigger
										value="swap"
										className="rounded-full px-6 text-sm"
									>
										Swap
									</TabsTrigger>
									<TabsTrigger
										value="send"
										className="rounded-full px-6 text-sm"
									>
										Send
									</TabsTrigger>
									<TabsTrigger
										value="buy"
										className="rounded-full px-6 text-sm"
									>
										Deposit
									</TabsTrigger>
								</TabsList>
							</div>

							<div className="min-h-60">
								<TabsContent value="swap">
									<SwapTab />
								</TabsContent>

								<TabsContent value="send">
									<SendTab />
								</TabsContent>

								<TabsContent value="buy">
									<Tabs defaultValue="stripe" className="w-full">
										<div className="flex justify-center mb-6">
											<TabsList className="bg-gray-100 rounded-full p-1 flex">
												<TabsTrigger
													value="stripe"
													className="rounded-full px-4 text-xs"
												>
													💳 Stripe
												</TabsTrigger>
												<TabsTrigger
													value="paypal"
													className="rounded-full px-4 text-xs"
												>
													🏛️ PayPal
												</TabsTrigger>
											</TabsList>
										</div>

										<TabsContent value="stripe">
											<BuyTab />
										</TabsContent>

										<TabsContent value="paypal">
											<PaypalBuyTab />
										</TabsContent>
									</Tabs>
								</TabsContent>
							</div>
						</Tabs>
					</CardContent>
				</Card>
			</div>
		</div>
	);
}

export default App;
