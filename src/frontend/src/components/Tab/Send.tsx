import { Actor, type ActorSubclass, HttpAgent } from "@dfinity/agent";
import { Principal } from "@dfinity/principal";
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
import { useAuth } from "@/hooks/useAuth";
import { idlFactory } from "../../../../declarations/icp_ledger_canister";
import type {
	_SERVICE,
	Account,
} from "../../../../declarations/icp_ledger_canister/icp_ledger_canister.did";

export function SendTab() {
	const { identity, principal } = useAuth();
	const [sendAmount, setSendAmount] = useState("");
	const [sendToken, setSendToken] = useState("ICP");
	const [recipientAddress, setRecipientAddress] = useState("");

	const handleSend = async () => {
		if (!identity) return;
		console.log("Send coins:", {
			sendAmount,
			sendToken,
			recipientAddress,
		});

		const agent = new HttpAgent({
			identity,
			host: "https://ic0.app",
		});

		const icp_ledger_canister: ActorSubclass<_SERVICE> = Actor.createActor(
			idlFactory,
			{
				agent,
				canisterId: "ryjl3-tyaaa-aaaaa-aaaba-cai",
			}
		);

		// const selfAccount: Account = {
		// 	owner: Principal.fromText(recipientAddress),
		// 	subaccount: [],
		// };

		// const resul = await icp_ledger_canister.account_balance({
		// 	account: await icp_ledger_canister.account_identifier(selfAccount),
		// });
		// console.log("resul", resul);

		// return;

		try {
			const account: Account = {
				owner: Principal.fromText(recipientAddress),
				subaccount: [],
			};

			// Convert ICP amount to e8s (1 ICP = 100,000,000 e8s)
			const amountInE8s = BigInt(
				Math.floor(parseFloat(sendAmount) * 100_000_000)
			);

			const result = await icp_ledger_canister.icrc1_transfer({
				to: account, // Required: recipient account
				amount: amountInE8s, // Required: amount in e8s (bigint)
				fee: [], // Optional: use default fee
				memo: [], // Optional: no memo
				from_subaccount: [], // Optional: use main account
				created_at_time: [], // Optional: ledger sets timestamp
			});
			console.log("result", result);

			// Check if transfer was successful
			if ("Ok" in result) {
				alert(`Transfer successful! Block index: ${result.Ok}`);
			} else {
				console.error("Transfer failed:", result.Err);
				alert(`Transfer failed: ${JSON.stringify(result.Err)}`);
			}
		} catch (error) {
			console.error("Error sending balance:", error);
			alert(`Error: ${JSON.stringify(error)}`);
		}
	};

	return (
		<div className="space-y-4 mt-0">
			{/* Send Amount Input */}
			<div className="relative">
				<Input
					value={sendAmount}
					onChange={(e) => setSendAmount(e.target.value)}
					placeholder="0"
					className="font-medium py-6 pr-28 bg-white border border-gray-200 rounded-xl shadow-sm"
				/>
				<div className="absolute right-3 top-1/2 transform -translate-y-1/2">
					<Select value={sendToken} onValueChange={setSendToken}>
						<SelectTrigger className="w-auto border-none bg-blue-100 rounded-full px-3 py-2 shadow-none">
							<div className="flex items-center gap-2">
								<div className="w-6 h-6 bg-blue-500 rounded-full flex items-center justify-center text-white text-xs">
									⟐
								</div>
								<SelectValue />
							</div>
						</SelectTrigger>
						<SelectContent>
							<SelectItem value="ICP">Icp</SelectItem>
						</SelectContent>
					</Select>
				</div>
			</div>

			{/* Recipient Address */}
			<div>
				<div className="text-sm text-gray-600 font-medium mb-3">
					Recipient Address
				</div>
				<Input
					value={recipientAddress}
					onChange={(e) => setRecipientAddress(e.target.value)}
					placeholder="vnkjq-...-tqe"
					className="font-medium py-6 bg-white border border-gray-200 rounded-xl shadow-sm"
				/>
			</div>

			{/* Action Button */}
			<Button onClick={handleSend} className="mt-4 w-full text-lg">
				Send
			</Button>
		</div>
	);
}
