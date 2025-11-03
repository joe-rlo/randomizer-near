// Vercel serverless function for the NEAR Contest API
const { connect, keyStores, utils } = require("near-api-js");
const express = require("express");
const cors = require("cors");

const app = express();
app.use(express.json());
app.use(cors());

// API Key validation middleware
function validateApiKey(req, res, next) {
    const apiKey = req.headers["x-api-key"] || req.headers["authorization"]?.replace("Bearer ", "");
    const validApiKey = process.env.API_KEY;

    if (!validApiKey) {
        console.error("API_KEY not configured in environment variables");
        return res.status(500).json({ error: "Server configuration error" });
    }

    if (!apiKey || apiKey !== validApiKey) {
        return res.status(401).json({ error: "Invalid or missing API key" });
    }

    next();
}

// NEAR connection configuration from environment variables
const nearConfig = {
    networkId: process.env.NEAR_NETWORK || "testnet",
    nodeUrl: process.env.NEAR_NODE_URL || "https://neart.lava.build",
    walletUrl: process.env.NEAR_WALLET_URL || "https://wallet.testnet.near.org",
    helperUrl: process.env.NEAR_HELPER_URL || "https://helper.testnet.near.org",
    explorerUrl: process.env.NEAR_EXPLORER_URL || "https://explorer.testnet.near.org",
};

// Get NEAR account ID from environment
const NEAR_ACCOUNT_ID = process.env.NEAR_ACCOUNT_ID;

if (!NEAR_ACCOUNT_ID) {
    console.error("NEAR_ACCOUNT_ID not configured in environment variables");
}

// Initialize NEAR connection
async function initNear() {
    const keyStore = new keyStores.InMemoryKeyStore();
    
    // If private key is provided, add it to the keystore
    if (process.env.NEAR_PRIVATE_KEY && NEAR_ACCOUNT_ID) {
        const keyPair = utils.KeyPair.fromString(process.env.NEAR_PRIVATE_KEY);
        await keyStore.setKey(nearConfig.networkId, NEAR_ACCOUNT_ID, keyPair);
    }
    
    const near = await connect({ ...nearConfig, keyStore });
    return near;
}

// Get NEAR account with error handling
async function getNearAccount(near) {
    if (!NEAR_ACCOUNT_ID) {
        throw new Error("NEAR_ACCOUNT_ID environment variable is not set");
    }
    
    try {
        const account = await near.account(NEAR_ACCOUNT_ID);
        return account;
    } catch (error) {
        console.error("Failed to get NEAR account:", error);
        throw new Error(`Failed to access NEAR account: ${error.message}`);
    }
}

// Contest contract interface
class ContestContract {
    constructor(account, contractId) {
        this.account = account;
        this.contractId = contractId;
    }

    async weightedRaffle(participants, winners) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "weighted_raffle",
            args: { participants, winners },
        });
    }

    async randomizeOutcome(outcomes) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "randomize_outcome",
            args: { outcomes },
        });
    }

    async batchWeightedRaffle(participants, winnersPerBatch, batchSize) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "batch_weighted_raffle",
            args: { participants, winners_per_batch: winnersPerBatch, batch_size: batchSize },
        });
    }

    async validateParticipants(participants) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "validate_participants",
            args: { participants },
        });
    }

    async getMaxParticipants() {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "get_max_participants",
            args: {},
        });
    }

    async rollDice(numDice, sides) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "roll_dice",
            args: { num_dice: numDice, sides },
        });
    }

    async drawCards(numCards) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "draw_cards",
            args: { num_cards: numCards },
        });
    }

    async getGameConfig(gameType) {
        return await this.account.functionCall({
            contractId: this.contractId,
            methodName: "get_game_config",
            args: { game_type: gameType },
        });
    }
}

// POST /api/raffle - Conduct a weighted raffle
app.post("/api/raffle", validateApiKey, async (req, res) => {
    try {
        const { participants, winners, contractId } = req.body;
        if (!participants || !winners || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const isValid = await contract.validateParticipants(participants);
        if (!isValid) {
            return res.status(400).json({ error: "Invalid participants list" });
        }
        const result = await contract.weightedRaffle(participants, winners);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Raffle error:", error);
        res.status(500).json({ error: error.message });
    }
});

// POST /api/outcome - Randomize an outcome
app.post("/api/outcome", validateApiKey, async (req, res) => {
    try {
        const { outcomes, contractId } = req.body;
        if (!outcomes || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const result = await contract.randomizeOutcome(outcomes);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Outcome randomization error:", error);
        res.status(500).json({ error: error.message });
    }
});

// POST /api/batch-raffle - Conduct batch raffle for large lists
app.post("/api/batch-raffle", validateApiKey, async (req, res) => {
    try {
        const { participants, winnersPerBatch, batchSize, contractId } = req.body;
        if (!participants || !winnersPerBatch || !batchSize || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const result = await contract.batchWeightedRaffle(participants, winnersPerBatch, batchSize);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Batch raffle error:", error);
        res.status(500).json({ error: error.message });
    }
});

// GET /api/limits - Get contract limits and capabilities
app.get("/api/limits", validateApiKey, async (req, res) => {
    try {
        const { contractId } = req.query;
        if (!contractId) {
            return res.status(400).json({ error: "Missing contractId parameter" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const maxParticipants = await contract.getMaxParticipants();
        res.json({ 
            success: true, 
            limits: {
                maxParticipants,
                recommendedBatchSize: 1000,
                gasEstimate: "~1000 gas per participant"
            }
        });
    } catch (error) {
        console.error("Limits error:", error);
        res.status(500).json({ error: error.message });
    }
});

// POST /api/dice - Roll dice for dice games
app.post("/api/dice", validateApiKey, async (req, res) => {
    try {
        const { numDice, sides, contractId } = req.body;
        if (!numDice || !sides || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const result = await contract.rollDice(numDice, sides);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Dice roll error:", error);
        res.status(500).json({ error: error.message });
    }
});

// POST /api/cards - Draw cards from a deck
app.post("/api/cards", validateApiKey, async (req, res) => {
    try {
        const { numCards, contractId } = req.body;
        if (!numCards || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const result = await contract.drawCards(numCards);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Card draw error:", error);
        res.status(500).json({ error: error.message });
    }
});

// GET /api/game-config - Get configuration for a specific game type
app.get("/api/game-config", validateApiKey, async (req, res) => {
    try {
        const { gameType, contractId } = req.query;
        if (!gameType || !contractId) {
            return res.status(400).json({ error: "Missing required parameters" });
        }
        const near = await initNear();
        const account = await getNearAccount(near);
        const contract = new ContestContract(account, contractId);
        const result = await contract.getGameConfig(gameType);
        res.json({ success: true, result });
    } catch (error) {
        console.error("Game config error:", error);
        res.status(500).json({ error: error.message });
    }
});

// Health check endpoint
app.get("/api/health", (req, res) => {
    res.json({ status: "healthy", timestamp: new Date().toISOString() });
});

module.exports = app;
