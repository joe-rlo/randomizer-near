# Multi-stage build for NEAR smart contract and Node.js API
FROM rust:1.70 as contract-builder

# Install NEAR CLI and dependencies
RUN apt-get update && apt-get install -y nodejs npm
RUN npm install -g near-cli

# Set working directory for contract
WORKDIR /app

# Copy contract files
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/

# Build the smart contract
RUN rustup target add wasm32-unknown-unknown
RUN cargo build --target wasm32-unknown-unknown --release

# Node.js API stage
FROM node:18-alpine

# Install NEAR CLI
RUN npm install -g near-cli

# Set working directory
WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy API files
COPY endpoint-example.js ./
COPY API-ENDPOINTS.md ./

# Copy built contract
COPY --from=contract-builder /app/target/wasm32-unknown-unknown/release/contest.wasm ./contract.wasm

# Create non-root user
RUN addgroup -g 1001 -S nodejs
RUN adduser -S nextjs -u 1001
USER nextjs

# Expose port
EXPOSE 3000

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD node -e "require('http').get('http://localhost:3000/health', (res) => { process.exit(res.statusCode === 200 ? 0 : 1) })"

# Start the API server
CMD ["npm", "start"]

