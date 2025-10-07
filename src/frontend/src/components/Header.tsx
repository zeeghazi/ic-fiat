import { Actor, HttpAgent } from "@dfinity/agent";
import { Loader2, TriangleAlert } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { useAuth } from "@/hooks/useAuth";
import {
	// icp_ledger_canister,
	idlFactory,
} from "../../../declarations/icp_ledger_canister";
import type { Account } from "../../../declarations/icp_ledger_canister/icp_ledger_canister.did";

export function Header() {
	const {
		isAuthenticated,
		principal,
		backendActor,
		login,
		logout,
		isInitializing,
		isLoading,
	} = useAuth();

	const [balance, setBalance] = useState<number | null>(null);
	const [isLoadingBalance, setIsLoadingBalance] = useState(false);
	const [icpBalance, setIcpBalance] = useState<number | null>(null);
	const [isLoadingIcpBalance, setIsLoadingIcpBalance] = useState(false);

	const loadBalance = useCallback(async () => {
		if (!backendActor || !isAuthenticated) {
			setBalance(null);
			return;
		}

		setIsLoadingBalance(true);
		try {
			const result = await backendActor.get_balance();
			if ("Ok" in result) {
				// Convert from cents to dollars
				setBalance(Number(result.Ok.balance) / 100);
			} else {
				console.error("Failed to load balance:", result.Err);
				setBalance(null);
			}
		} catch (error) {
			console.error("Error loading balance:", error);
			setBalance(null);
		} finally {
			setIsLoadingBalance(false);
		}
	}, [backendActor, isAuthenticated]);

	const loadIcpBalance = useCallback(async () => {
		if (!principal) return;

		const agent = new HttpAgent({
			host: "https://ic0.app",
		});

		let icp_ledger_canister = Actor.createActor(idlFactory, {
			agent,
			canisterId: "ryjl3-tyaaa-aaaaa-aaaba-cai",
		});
		if (!icp_ledger_canister) {
			setIcpBalance(null);
			return;
		}

		setIsLoadingIcpBalance(true);
		try {
			const account: Account = {
				owner: principal,
				subaccount: [],
			};
			const balance = await icp_ledger_canister.icrc1_balance_of(account);
			setIcpBalance(Number(balance) / 100_000_000); // Convert e8s to ICP
		} catch (error) {
			console.error("Error loading balance:", error);
			setIcpBalance(null);
		} finally {
			setIsLoadingIcpBalance(false);
		}
	}, [principal]);

	useEffect(() => {
		loadBalance();
		loadIcpBalance();
	}, [loadBalance, loadIcpBalance]);

	const handleConnect = async () => {
		try {
			if (isAuthenticated) {
				await logout();
				setBalance(null);
			} else {
				await login();
			}
		} catch (error) {
			console.error("Authentication failed:", error);
		}
	};

	const handleWhoami = async () => {
		console.log("whoami", principal?.toText());
	};

	const handleSwap = async () => {
		if (!backendActor) {
			alert("Please connect first!");
			return;
		}

		try {
			const result = await backendActor.swap_usd_to_icp();
			console.log(result);
		} catch (error) {
			console.error("Error calling swap:", error);
			alert(`Error: ${error}`);
		}
	};
	return (
		<header className="absolute top-6 right-6 flex items-center gap-2">
			<Button onClick={handleWhoami}>Whoami</Button>
			<Button onClick={handleSwap}>Swap</Button>

			{isAuthenticated && (
				<>
					<div className="p-1 px-2 font-semibold text-lg bg-white/90 backdrop-blur-sm rounded-lg border border-gray-200 shadow-sm">
						{isLoadingBalance ? (
							<Loader2 className="animate-spin" />
						) : balance !== null ? (
							<button
								type="button"
								onClick={loadBalance}
								className="cursor-pointer bg-transparent border-none p-0 m-0 font-inherit"
								aria-label="Reload balance"
							>
								${balance}
							</button>
						) : (
							<TriangleAlert />
						)}
					</div>

					<div className="p-1 px-2 font-semibold text-lg bg-white/90 backdrop-blur-sm rounded-lg border border-gray-200 shadow-sm">
						{isLoadingIcpBalance ? (
							<Loader2 className="animate-spin" />
						) : icpBalance !== null ? (
							<button
								type="button"
								onClick={loadIcpBalance}
								className="cursor-pointer bg-transparent border-none p-0 m-0 font-inherit"
								aria-label="Reload icp balance"
							>
								{icpBalance.toFixed(8)} ICP
							</button>
						) : (
							<TriangleAlert />
						)}
					</div>
				</>
			)}
			<Button
				onClick={handleConnect}
				disabled={isInitializing || isLoading}
			>
				{isInitializing || isLoading
					? "Loading..."
					: isAuthenticated
					? `Disconnect (${principal?.toString().slice(0, 8)}...)`
					: "Connect"}
			</Button>
		</header>
	);
}
