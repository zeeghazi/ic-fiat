import type { Identity } from "@dfinity/agent";
import { Actor, HttpAgent } from "@dfinity/agent";
import { AuthClient } from "@dfinity/auth-client";
import type { Principal } from "@dfinity/principal";
import { useEffect, useState } from "react";
import { canisterId, idlFactory } from "../../../declarations/backend";
import type { _SERVICE } from "../../../declarations/backend/backend.did";

const local = process.env.DFX_NETWORK === "local";

const createBackendActor = async (
	identity: Identity,
): Promise<_SERVICE | null> => {
	if (!canisterId) return null;

	const agent = new HttpAgent({
		identity,
		host: local ? "http://localhost:4943" : "https://ic0.app",
	});

	if (local) {
		try {
			await agent.fetchRootKey();
		} catch (err) {
			console.warn("Unable to fetch root key:", err);
		}
	}

	return Actor.createActor(idlFactory, {
		agent,
		canisterId,
	});
};

export interface AuthState {
	isAuthenticated: boolean;
	identity: Identity | null;
	principal: Principal | null;
	authClient: AuthClient | null;
	backendActor: _SERVICE | null;
}

export const useAuth = () => {
	const [authState, setAuthState] = useState<AuthState>({
		isAuthenticated: false,
		identity: null,
		principal: null,
		authClient: null,
		backendActor: null,
	});

	const [isInitializing, setIsInitializing] = useState(true);
	const [isLoading, setIsLoading] = useState(false);

	useEffect(() => {
		const initAuth = async () => {
			const authClient = await AuthClient.create();
			const isAuthenticated = await authClient.isAuthenticated();

			if (isAuthenticated) {
				const identity = authClient.getIdentity();
				const principal = identity.getPrincipal();
				const backendActor = await createBackendActor(identity);

				setAuthState({
					isAuthenticated: true,
					identity,
					principal,
					authClient,
					backendActor,
				});
			} else {
				setAuthState({
					isAuthenticated: false,
					identity: null,
					principal: null,
					authClient,
					backendActor: null,
				});
			}

			setIsInitializing(false);
		};

		initAuth();
	}, []);

	const login = async () => {
		if (!authState.authClient) return;

		setIsLoading(true);
		try {
			return new Promise<void>((resolve, reject) => {
				authState.authClient?.login({
					identityProvider: local
						? "http://rdmx6-jaaaa-aaaaa-aaadq-cai.localhost:4943"
						: "https://identity.ic0.app",
					onSuccess: async () => {
						try {
							const identity =
								authState.authClient?.getIdentity();
							if (!identity) {
								setIsLoading(false);
								reject(new Error("Failed to get identity"));
								return;
							}
							const principal = identity.getPrincipal();
							const backendActor =
								await createBackendActor(identity);

							setAuthState((prev) => ({
								...prev,
								isAuthenticated: true,
								identity,
								principal,
								backendActor,
							}));

							setIsLoading(false);
							resolve();
						} catch (error) {
							console.error("Error during login success:", error);
							setIsLoading(false);
							reject(error);
						}
					},
					onError: (error) => {
						console.error("Login failed:", error);
						setIsLoading(false);
						reject(error);
					},
				});
			});
		} catch (error) {
			setIsLoading(false);
			throw error;
		}
	};

	const logout = async () => {
		if (!authState.authClient) return;

		setIsLoading(true);
		try {
			await authState.authClient.logout();

			setAuthState((prev) => ({
				...prev,
				isAuthenticated: false,
				identity: null,
				principal: null,
				backendActor: null,
			}));
		} finally {
			setIsLoading(false);
		}
	};

	return {
		...authState,
		login,
		logout,
		isInitializing,
		isLoading,
	};
};
