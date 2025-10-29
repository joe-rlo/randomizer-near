#!/bin/bash

# Game Randomizer Middleware Deployment Script
# This script handles the complete deployment of the smart contract and API server

set -e

echo "🎲 Game Randomizer Middleware Deployment"
echo "========================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if required tools are installed
check_requirements() {
    echo "🔍 Checking requirements..."
    
    if ! command -v near &> /dev/null; then
        echo -e "${RED}❌ NEAR CLI not found. Please install it first:${NC}"
        echo "npm install -g near-cli"
        exit 1
    fi
    
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}❌ Rust/Cargo not found. Please install it first:${NC}"
        echo "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        exit 1
    fi
    
    if ! command -v node &> /dev/null; then
        echo -e "${RED}❌ Node.js not found. Please install it first:${NC}"
        echo "Visit: https://nodejs.org/"
        exit 1
    fi
    
    echo -e "${GREEN}✅ All requirements met${NC}"
}

# Build the smart contract
build_contract() {
    echo "🔨 Building smart contract..."
    
    # Add wasm32 target if not present
    rustup target add wasm32-unknown-unknown
    
    # Build the contract
    cargo build --target wasm32-unknown-unknown --release
    
    if [ -f "target/wasm32-unknown-unknown/release/contest.wasm" ]; then
        echo -e "${GREEN}✅ Contract built successfully${NC}"
    else
        echo -e "${RED}❌ Contract build failed${NC}"
        exit 1
    fi
}

# Deploy the smart contract
deploy_contract() {
    echo "🚀 Deploying smart contract..."
    
    # Check if contract ID is provided
    if [ -z "$CONTRACT_ID" ]; then
        echo -e "${YELLOW}⚠️  CONTRACT_ID not set. Please set it in your environment:${NC}"
        echo "export CONTRACT_ID=your-contract.testnet"
        exit 1
    fi
    
    # Deploy the contract
    near deploy --wasmFile target/wasm32-unknown-unknown/release/contest.wasm --accountId $CONTRACT_ID
    
    # Initialize the contract
    near call $CONTRACT_ID new --accountId $CONTRACT_ID
    
    echo -e "${GREEN}✅ Contract deployed and initialized${NC}"
    echo "Contract ID: $CONTRACT_ID"
}

# Install Node.js dependencies
install_dependencies() {
    echo "📦 Installing Node.js dependencies..."
    
    if [ -f "package.json" ]; then
        npm install
        echo -e "${GREEN}✅ Dependencies installed${NC}"
    else
        echo -e "${YELLOW}⚠️  No package.json found, skipping npm install${NC}"
    fi
}

# Run tests
run_tests() {
    echo "🧪 Running tests..."
    
    # Test the smart contract
    cargo test
    
    echo -e "${GREEN}✅ All tests passed${NC}"
}

# Start the API server
start_server() {
    echo "🌐 Starting API server..."
    
    if [ "$1" = "docker" ]; then
        echo "🐳 Starting with Docker..."
        docker-compose up -d
        echo -e "${GREEN}✅ Server started with Docker${NC}"
    else
        echo "🚀 Starting with Node.js..."
        node endpoint-example.js &
        SERVER_PID=$!
        echo -e "${GREEN}✅ Server started (PID: $SERVER_PID)${NC}"
        echo "API available at: http://localhost:3000"
    fi
}

# Main deployment function
main() {
    local mode=${1:-"local"}
    
    echo "Starting deployment in $mode mode..."
    
    check_requirements
    build_contract
    run_tests
    
    if [ "$mode" = "contract-only" ]; then
        deploy_contract
        echo -e "${GREEN}🎉 Contract deployment complete!${NC}"
    elif [ "$mode" = "api-only" ]; then
        install_dependencies
        start_server
        echo -e "${GREEN}🎉 API server deployment complete!${NC}"
    else
        deploy_contract
        install_dependencies
        start_server $mode
        echo -e "${GREEN}🎉 Full deployment complete!${NC}"
    fi
    
    echo ""
    echo "📋 Next steps:"
    echo "1. Update your .env file with the correct CONTRACT_ID"
    echo "2. Test the API endpoints using the examples in API-ENDPOINTS.md"
    echo "3. Configure your production environment variables"
    echo ""
    echo "🔗 API Documentation: http://localhost:3000/health"
}

# Handle command line arguments
case "${1:-"local"}" in
    "docker")
        main "docker"
        ;;
    "contract-only")
        main "contract-only"
        ;;
    "api-only")
        main "api-only"
        ;;
    "local"|*)
        main "local"
        ;;
esac

