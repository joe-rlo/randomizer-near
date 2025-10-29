# Game Randomizer Middleware - Deployment Guide

This guide covers deploying the Game Randomizer Middleware as a complete solution for multiple game types requiring randomization.

## 🚀 Quick Start

### Prerequisites

1. **Rust** (1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **NEAR CLI**
   ```bash
   npm install -g near-cli
   ```

3. **Node.js** (18+)
   ```bash
   # Visit https://nodejs.org/ or use nvm
   nvm install 18
   ```

4. **Docker** (optional, for containerized deployment)
   ```bash
   # Visit https://docs.docker.com/get-docker/
   ```

### One-Command Deployment

```bash
# Deploy everything (contract + API server)
./deploy.sh

# Deploy with Docker
./deploy.sh docker

# Deploy only the smart contract
./deploy.sh contract-only

# Deploy only the API server
./deploy.sh api-only
```

## 📋 Manual Deployment Steps

### 1. Smart Contract Deployment

```bash
# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Deploy to NEAR testnet
export CONTRACT_ID=your-contract.testnet
near deploy --wasmFile target/wasm32-unknown-unknown/release/contest.wasm --accountId $CONTRACT_ID

# Initialize the contract
near call $CONTRACT_ID new --accountId $CONTRACT_ID
```

### 2. API Server Deployment

```bash
# Install dependencies
npm install

# Configure environment
cp env.example .env
# Edit .env with your contract details

# Start the server
npm start
```

### 3. Docker Deployment

```bash
# Build and start with Docker Compose
docker-compose up -d

# Or build the image manually
docker build -t game-randomizer-middleware .
docker run -p 3000:3000 --env-file .env game-randomizer-middleware
```

## 🔧 Configuration

### Environment Variables

Create a `.env` file based on `env.example`:

```bash
# NEAR Protocol Configuration
NEAR_NETWORK=testnet
NEAR_NODE_URL=https://rpc.testnet.near.org
NEAR_WALLET_URL=https://wallet.testnet.near.org
NEAR_HELPER_URL=https://helper.testnet.near.org
NEAR_EXPLORER_URL=https://explorer.testnet.near.org

# Account Configuration
NEAR_ACCOUNT_ID=your-account.testnet
CONTRACT_ID=your-contract.testnet

# Server Configuration
PORT=3000
NODE_ENV=production
```

### Production Configuration

For production deployment:

1. **Use Mainnet**: Change `NEAR_NETWORK=mainnet` and update URLs
2. **Secure Keys**: Store private keys securely (use key management services)
3. **Load Balancing**: Use multiple API instances behind a load balancer
4. **Monitoring**: Add logging and monitoring (Prometheus, Grafana)
5. **SSL/TLS**: Configure HTTPS with reverse proxy (Nginx)

## 🌐 API Endpoints

Once deployed, your middleware provides these endpoints:

### Game Types Supported

- **🎲 Dice Games**: `/api/dice`
- **🃏 Card Games**: `/api/cards`
- **🎰 Lotteries**: `/api/raffle`
- **🎯 Random Outcomes**: `/api/outcome`
- **📦 Batch Processing**: `/api/batch-raffle`
- **⚙️ Configuration**: `/api/game-config`

### Example Usage

```bash
# Roll dice
curl -X POST http://localhost:3000/api/dice \
  -H "Content-Type: application/json" \
  -d '{"numDice": 2, "sides": 6, "contractId": "your-contract.testnet"}'

# Draw cards
curl -X POST http://localhost:3000/api/cards \
  -H "Content-Type: application/json" \
  -d '{"numCards": 5, "contractId": "your-contract.testnet"}'

# Conduct raffle
curl -X POST http://localhost:3000/api/raffle \
  -H "Content-Type: application/json" \
  -d '{
    "participants": [
      {"wallet": "alice.near", "weight": 5},
      {"wallet": "bob.near", "weight": 3}
    ],
    "winners": 1,
    "contractId": "your-contract.testnet"
  }'
```

## 🏗️ Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   Game Client   │───▶│   API Server     │───▶│  NEAR Contract  │
│   (Your Game)   │    │  (Node.js)      │    │  (Rust/WASM)    │
└─────────────────┘    └──────────────────┘    └─────────────────┘
                                │
                                ▼
                       ┌──────────────────┐
                       │   NEAR Network   │
                       │  (Blockchain)    │
                       └──────────────────┘
```

## 🔒 Security Considerations

1. **Private Keys**: Never commit private keys to version control
2. **Rate Limiting**: Implement rate limiting for API endpoints
3. **Input Validation**: All inputs are validated on-chain
4. **Gas Limits**: Contract optimized for gas efficiency
5. **Randomness**: Uses NEAR's cryptographically secure randomness

## 📊 Monitoring & Maintenance

### Health Checks

```bash
# Check API health
curl http://localhost:3000/health

# Check contract status
near view $CONTRACT_ID get_max_participants
```

### Logs

```bash
# Docker logs
docker-compose logs -f

# Node.js logs
npm run dev  # Development mode with auto-restart
```

### Performance

- **Max Participants**: 1,000,000 per raffle
- **Batch Size**: 1,000 participants recommended
- **Gas Usage**: ~1,000 gas per participant
- **Response Time**: < 2 seconds for most operations

## 🚨 Troubleshooting

### Common Issues

1. **Contract Deployment Fails**
   - Check NEAR account has sufficient balance
   - Verify account permissions
   - Ensure contract ID is available

2. **API Server Won't Start**
   - Check environment variables
   - Verify Node.js version (18+)
   - Check port availability

3. **Docker Issues**
   - Ensure Docker is running
   - Check Docker Compose version
   - Verify .env file exists

### Debug Commands

```bash
# Test contract locally
cargo test

# Check NEAR connection
near status

# Test API endpoints
curl -X GET http://localhost:3000/health

# View contract state
near view $CONTRACT_ID get_max_participants
```

## 🔄 Updates & Maintenance

### Contract Updates

```bash
# Rebuild and redeploy
cargo build --target wasm32-unknown-unknown --release
near deploy --wasmFile target/wasm32-unknown-unknown/release/contest.wasm --accountId $CONTRACT_ID
```

### API Updates

```bash
# Update dependencies
npm update

# Restart server
docker-compose restart
# or
pm2 restart game-randomizer-api
```

## 📈 Scaling

For high-traffic applications:

1. **Multiple API Instances**: Deploy multiple API servers
2. **Load Balancer**: Use Nginx or AWS ALB
3. **Database**: Add Redis for caching
4. **Monitoring**: Implement comprehensive monitoring
5. **CDN**: Use CloudFlare or AWS CloudFront

## 🎯 Game Integration Examples

### JavaScript/TypeScript

```javascript
// Dice game integration
const response = await fetch('http://localhost:3000/api/dice', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    numDice: 2,
    sides: 6,
    contractId: 'your-contract.testnet'
  })
});
const result = await response.json();
console.log('Dice roll:', result.result.dice_values);
```

### Python

```python
import requests

# Card game integration
response = requests.post('http://localhost:3000/api/cards', json={
    'numCards': 5,
    'contractId': 'your-contract.testnet'
})
result = response.json()
print('Drawn cards:', result['result']['drawn_cards'])
```

## 📞 Support

- **Documentation**: Check `readme.md` and `API-ENDPOINTS.md`
- **Issues**: Open GitHub issues for bugs
- **Community**: Join NEAR Protocol Discord
- **Examples**: See `endpoint-example.js` for implementation details

---

**Ready to deploy?** Run `./deploy.sh` and start building your game! 🎮

