const express = require('express');
const { ApiPromise, WsProvider, Keyring } = require('@polkadot/api');

// 1. Import the utility function from Polkadot
const { stringToHex } = require('@polkadot/util');

const app = express();
app.use(express.json());

let api;
let alice; 

async function connectToBlockchain() {
    const blockchainUrl = process.env.BLOCKCHAIN_URL || 'ws://127.0.0.1:9944';
    console.log(`🔌 Connecting to blockchain at ${blockchainUrl}`);
    const wsProvider = new WsProvider(blockchainUrl);
    api = await ApiPromise.create({ provider: wsProvider });
    
    const keyring = new Keyring({ type: 'sr25519' });
    alice = keyring.addFromUri('//Alice');
    console.log("🔗 Connected to Substrate. Alice's address:", alice.address);
}

app.post('/api/deploy', async (req, res) => {
    try {
        // Now you can accept plain text like "ubuntu:latest"
        const { image, cpu_cores, ram_mb } = req.body;
        console.log(`📩 Webhook received for image: ${image}`);

        // 2. Convert the plain text string into a Hex String for the blockchain
        const imageAsHex = stringToHex(image);

        // 3. Pass the Hex version into the transaction
        const tx = api.tx.template.requestDeployment(imageAsHex, cpu_cores, ram_mb);

        const hash = await tx.signAndSend(alice);
        
        console.log(`✅ Transaction submitted! Hash: ${hash.toHex()}`);
        res.status(200).json({ success: true, txHash: hash.toHex() });

    } catch (error) {
        console.error("❌ Failed to submit transaction:", error);
        res.status(500).json({ success: false, error: error.message });
    }
});

app.listen(3000, async () => {
    await connectToBlockchain();
    console.log('🚀 Relayer API listening on http://localhost:3000/api/deploy');
});