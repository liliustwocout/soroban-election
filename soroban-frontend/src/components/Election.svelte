<script>
	import { onMount } from 'svelte';
	import { Client as ElectionClient, networks } from 'election';

	// Wallet connection state
	let walletConnected = false;
	let publicKey = '';
	let freighterAvailable = false;
	let contractClient;

	// Election state
	let voters = [];
	let results = new Map();
	let voterId = '';
	let candidate = '';
	let message = '';

	// Freighter API functions
	let isConnected, requestAccess, getPublicKey, signTransaction;

	onMount(() => {
		// Check for Freighter extension on mount
		checkFreighterExtension();
		
		// Add event listener for when Freighter becomes available
		if (typeof window !== 'undefined') {
			window.addEventListener('freighter-ready', () => {
				console.log('Freighter ready event received');
				checkFreighterExtension();
			});
		}
	});

	// Check if Freighter extension is installed and available
	function checkFreighterExtension() {
		try {
			// Check for window.freighter
			if (typeof window !== 'undefined' && window.freighter) {
				console.log('Freighter extension found via window.freighter');
				freighterAvailable = true;
				loadFreighterAPI();
				message = 'Freighter wallet detected. Click "Connect Wallet" to start.';
				return;
			}

			// Check for window.stellar.freighter
			if (typeof window !== 'undefined' && window.stellar && window.stellar.freighter) {
				console.log('Freighter extension found via window.stellar.freighter');
				freighterAvailable = true;
				loadFreighterAPI();
				message = 'Freighter wallet detected. Click "Connect Wallet" to start.';
				return;
			}

			// No extension found
			freighterAvailable = false;
			message = 'Freighter wallet not detected. Please install Freighter extension from https://www.freighter.app/';
			console.log('Freighter extension not found');
			
		} catch (error) {
			console.error('Error checking Freighter extension:', error);
			freighterAvailable = false;
			message = 'Error checking for Freighter extension. Please refresh the page.';
		}
	}

	// Load Freighter API functions from extension
	function loadFreighterAPI() {
		try {
			if (typeof window !== 'undefined' && window.freighter) {
				isConnected = window.freighter.isConnected;
				requestAccess = window.freighter.requestAccess;
				getPublicKey = window.freighter.getPublicKey;
				signTransaction = window.freighter.signTransaction;
				console.log('Freighter API loaded from window.freighter');
			} else if (typeof window !== 'undefined' && window.stellar && window.stellar.freighter) {
				isConnected = window.stellar.freighter.isConnected;
				requestAccess = window.stellar.freighter.requestAccess;
				getPublicKey = window.stellar.freighter.getPublicKey;
				signTransaction = window.stellar.freighter.signTransaction;
				console.log('Freighter API loaded from window.stellar.freighter');
			} else {
				throw new Error('Freighter extension not available');
			}

			console.log('API functions loaded:', {
				isConnected: typeof isConnected,
				requestAccess: typeof requestAccess,
				getPublicKey: typeof getPublicKey,
				signTransaction: typeof signTransaction
			});
		} catch (error) {
			console.error('Failed to load Freighter API:', error);
			isConnected = null;
			requestAccess = null;
			getPublicKey = null;
			signTransaction = null;
		}
	}

	// Initialize contract client
	function initializeContractClient() {
		try {
			// Get wallet object
			let wallet = null;
			if (typeof window !== 'undefined') {
				wallet = window.freighter || (window.stellar && window.stellar.freighter);
			}

			if (!wallet) {
				throw new Error('Freighter wallet not found');
			}

			contractClient = new ElectionClient({
				...networks.testnet,
				rpcUrl: 'https://soroban-testnet.stellar.org:443',
				wallet: wallet
			});
			
			message = 'Contract client initialized successfully!';
			console.log('Contract client initialized');
		} catch (error) {
			console.error('Failed to initialize contract client:', error);
			message = 'Failed to initialize contract client: ' + error.message;
		}
	}

	// Connect to Freighter wallet
	async function connectWallet() {
		try {
			// Check if extension is available
			if (!freighterAvailable) {
				message = 'Freighter extension not detected. Please install it first from https://www.freighter.app/';
				return;
			}

			// Check if API functions are loaded
			if (!requestAccess || !getPublicKey || typeof requestAccess !== 'function' || typeof getPublicKey !== 'function') {
				message = 'Freighter API not loaded. Please refresh the page.';
				return;
			}

			// Request access to Freighter wallet
			const access = await requestAccess();
			if (access.error) {
				throw new Error('Failed to request access: ' + access.error);
			}

			// Get public key
			const keyResult = await getPublicKey();
			if (keyResult.error) {
				throw new Error('Failed to get public key: ' + keyResult.error);
			}

			publicKey = keyResult.publicKey;
			walletConnected = true;
			
			// Initialize contract client
			initializeContractClient();
			
			message = 'Wallet connected successfully!';
		} catch (error) {
			console.error('Wallet connection error:', error);
			message = 'Failed to connect wallet: ' + error.message;
		}
	}

	// Register voter
	async function registerVoter() {
		if (!voterId || !walletConnected || !contractClient) return;

		try {
			const tx = await contractClient.register_voter({ voter_id: voterId });
			const result = await tx.signAndSend();
			
			if (result.result) {
				message = 'Voter registered successfully!';
				voterId = '';
			} else {
				message = 'Failed to register voter: Transaction failed';
			}
		} catch (error) {
			console.error('Register voter error:', error);
			message = 'Failed to register voter: ' + error.message;
		}
	}

	// Vote for candidate
	async function vote() {
		if (!voterId || !candidate || !walletConnected || !contractClient) return;

		try {
			const tx = await contractClient.vote({ voter_id: voterId, candidate: candidate });
			const result = await tx.signAndSend();
			
			if (result.result) {
				message = 'Vote cast successfully!';
				voterId = '';
				candidate = '';
				await getResults();
			} else {
				message = 'Failed to vote: Transaction failed';
			}
		} catch (error) {
			console.error('Vote error:', error);
			message = 'Failed to vote: ' + error.message;
		}
	}

	// Get election results
	async function getResults() {
		if (!contractClient) return;

		try {
			const tx = await contractClient.get_results();
			const result = await tx.simulate();
			
			if (result.result) {
				results = result.result;
				message = 'Results updated!';
			} else {
				message = 'Failed to get results: Simulation failed';
			}
		} catch (error) {
			console.error('Get results error:', error);
			message = 'Failed to get results: ' + error.message;
		}
	}

	// Refresh extension detection
	function refreshDetection() {
		checkFreighterExtension();
	}
</script>

<div class="election-app">
	<h1>Soroban Election</h1>

	{#if !walletConnected}
		<div class="wallet-section">
			<button on:click={connectWallet} disabled={!freighterAvailable}>
				{freighterAvailable ? 'Connect Freighter Wallet' : 'Install Freighter Wallet'}
			</button>
			<button on:click={refreshDetection} class="refresh-btn">
				Refresh Detection
			</button>
		</div>
	{:else}
		<div class="wallet-info">
			<p>✅ Connected: {publicKey.slice(0, 8)}...{publicKey.slice(-8)}</p>
			<p>Network: Testnet</p>
		</div>
	{/if}

	<div class="section">
		<h2>Register Voter</h2>
		<input bind:value={voterId} placeholder="Enter voter ID" />
		<button on:click={registerVoter} disabled={!walletConnected || !voterId.trim()}>
			Register
		</button>
		{#if voterId && !voterId.trim()}
			<p class="warning">Voter ID cannot be empty</p>
		{/if}
	</div>

	<div class="section">
		<h2>Vote</h2>
		<input bind:value={voterId} placeholder="Your voter ID" />
		<input bind:value={candidate} placeholder="Candidate name" />
		<button on:click={vote} disabled={!walletConnected || !voterId || !candidate}>Vote</button>
	</div>

	<div class="section">
		<h2>Results</h2>
		<button on:click={getResults} disabled={!walletConnected}>Get Results</button>
		{#if results.size > 0}
			<ul>
				{#each Array.from(results.entries()) as [candidate, votes]}
					<li>{candidate}: {votes} votes</li>
				{/each}
			</ul>
		{:else}
			<p>No votes yet. Register voters and cast votes to see results.</p>
		{/if}
	</div>

	<p class="message">{message}</p>
	
	{#if !freighterAvailable}
		<div class="help-section">
			<h3>Hướng dẫn cài đặt Freighter Wallet:</h3>
			<ol>
				<li>Truy cập <a href="https://www.freighter.app/" target="_blank">https://www.freighter.app/</a></li>
				<li>Click "Download" và chọn trình duyệt của bạn (Chrome, Firefox, Edge)</li>
				<li>Cài đặt extension từ Chrome Web Store hoặc Firefox Add-ons</li>
				<li>Kích hoạt extension trong trình duyệt</li>
				<li>Refresh trang này và click "Refresh Detection"</li>
			</ol>
			<p><strong>Lưu ý:</strong> Extension cần được kích hoạt và cho phép truy cập vào trang web này.</p>
			
			<div class="debug-info">
				<h4>Debug Information:</h4>
				<p>Window object: {typeof window !== 'undefined' ? 'Available' : 'Not available'}</p>
				<p>window.freighter: {typeof window !== 'undefined' && window.freighter ? 'Found' : 'Not found'}</p>
				<p>window.stellar.freighter: {typeof window !== 'undefined' && window.stellar && window.stellar.freighter ? 'Found' : 'Not found'}</p>
				<p>Extension detected: {freighterAvailable ? 'Yes' : 'No'}</p>
				<p>API functions loaded: {isConnected && requestAccess && getPublicKey ? 'Yes' : 'No'}</p>
				<p>Status: {freighterAvailable ? 'Ready to connect' : 'Extension not installed'}</p>
			</div>
		</div>
	{/if}
</div>

<style>
	.election-app {
		max-width: 600px;
		margin: 0 auto;
		padding: 20px;
		font-family: Arial, sans-serif;
	}

	.section {
		margin-bottom: 20px;
		padding: 15px;
		border: 1px solid #ddd;
		border-radius: 5px;
	}

	input {
		margin-right: 10px;
		padding: 5px;
	}

	button {
		padding: 5px 10px;
		background-color: #007bff;
		color: white;
		border: none;
		border-radius: 3px;
		cursor: pointer;
	}

	button:disabled {
		background-color: #ccc;
		cursor: not-allowed;
	}

	button:hover:not(:disabled) {
		background-color: #0056b3;
	}

	.wallet-section {
		display: flex;
		gap: 10px;
		align-items: center;
		margin-bottom: 20px;
	}

	.wallet-info {
		background-color: #d4edda;
		border: 1px solid #c3e6cb;
		border-radius: 5px;
		padding: 10px;
		margin-bottom: 20px;
	}

	.wallet-info p {
		margin: 5px 0;
		color: #155724;
	}

	.refresh-btn {
		background-color: #28a745;
		font-size: 14px;
		padding: 8px 12px;
	}

	.refresh-btn:hover {
		background-color: #218838;
	}

	.help-section {
		margin-top: 20px;
		padding: 15px;
		background-color: #f8f9fa;
		border: 1px solid #dee2e6;
		border-radius: 5px;
	}

	.help-section h3 {
		margin-top: 0;
		color: #495057;
	}

	.help-section ol {
		margin: 10px 0;
		padding-left: 20px;
	}

	.help-section li {
		margin: 5px 0;
		line-height: 1.4;
	}

	.help-section a {
		color: #007bff;
		text-decoration: none;
	}

	.help-section a:hover {
		text-decoration: underline;
	}

	.debug-info {
		margin-top: 15px;
		padding: 10px;
		background-color: #e9ecef;
		border: 1px solid #ced4da;
		border-radius: 3px;
		font-size: 14px;
	}

	.debug-info h4 {
		margin: 0 0 10px 0;
		color: #495057;
		font-size: 16px;
	}

	.debug-info p {
		margin: 5px 0;
		font-family: monospace;
	}

	.message {
		margin-top: 20px;
		padding: 10px;
		background-color: #f0f0f0;
		border-radius: 3px;
	}

	ul {
		list-style-type: none;
		padding: 0;
	}

	li {
		padding: 5px 0;
		border-bottom: 1px solid #eee;
	}

	.warning {
		color: #dc3545;
		font-size: 14px;
		margin: 5px 0;
		font-style: italic;
	}
</style>