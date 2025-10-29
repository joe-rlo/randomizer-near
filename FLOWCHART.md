# Game Randomizer Middleware - System Flowchart

## High-Level System Architecture

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                              GAME RANDOMIZER MIDDLEWARE                         │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  ┌─────────────────┐    ┌──────────────────┐    ┌─────────────────────────────┐  │
│  │   Game Client   │───▶│   API Server     │───▶│    NEAR Smart Contract     │  │
│  │   (Your Game)   │    │   (Node.js)      │    │      (Rust/WASM)           │  │
│  │                 │    │                  │    │                            │  │
│  │ • Web Apps      │    │ • Express.js     │    │ • Weighted Raffles         │  │
│  │ • Mobile Apps  │    │ • CORS Support    │    │ • Dice Rolling             │  │
│  │ • Desktop Apps │    │ • Input Validation│   │ • Card Drawing             │  │
│  │ • Backend APIs  │    │ • Error Handling │   │ • Outcome Randomization   │  │
│  └─────────────────┘    └──────────────────┘    │ • Batch Processing        │  │
│           │                        │              │ • Game Configuration     │  │
│           │                        │              │ • Participant Validation │  │
│           │                        │              └─────────────────────────────┘  │
│           │                        │                        │                    │
│           │                        │                        ▼                    │
│           │                        │              ┌─────────────────────────────┐  │
│           │                        │              │      NEAR Network          │  │
│           │                        │              │     (Blockchain)           │  │
│           │                        │              │                            │  │
│           │                        │              │ • Cryptographically Secure │  │
│           │                        │              │ • Decentralized          │  │
│           │                        │              │ • Immutable Results        │  │
│           │                        │              │ • Gas-based Execution      │  │
│           │                        │              └─────────────────────────────┘  │
│           │                        │                                             │
│           │                        ▼                                             │
│           │              ┌──────────────────┐                                   │
│           │              │   Deployment     │                                   │
│           │              │   Options        │                                   │
│           │              │                  │                                   │
│           │              │ • Docker         │                                   │
│           │              │ • Manual         │                                   │
│           │              │ • One-Command    │                                   │
│           │              └──────────────────┘                                   │
│           │                                                                     │
│           └─────────────────────────────────────────────────────────────────────┘
└─────────────────────────────────────────────────────────────────────────────────┘
```

## Request Flow Diagram

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Game     │    │   API       │    │   NEAR      │    │   NEAR     │
│   Client   │───▶│   Server    │───▶│   Contract  │───▶│   Network  │
│            │    │             │    │             │    │            │
│ • HTTP     │    │ • Validate  │    │ • Process   │    │ • Execute  │
│ • JSON     │    │ • Transform │    │ • Randomize │    │ • Store    │
│ • Auth     │    │ • Call      │    │ • Calculate │    │ • Return   │
└─────────────┘    └─────────────┘    └─────────────┘    └─────────────┘
       │                   │                   │                   │
       │                   │                   │                   │
       ▼                   ▼                   ▼                   ▼
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│  Response  │◀───│  Response  │◀───│  Response  │◀───│  Response  │
│  Processing│    │  Processing│    │  Processing│    │  Processing│
└─────────────┘    └─────────────┘    └─────────────┘    └─────────────┘
```

## Weighted Raffle Algorithm Flow

```
┌─────────────────┐
│   Start Raffle  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Validate Inputs │
│ • Participants  │
│ • Winner Count  │
│ • Weights       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Process Weights │
│ • Default = 1   │
│ • Calculate Sum │
│ • Check Valid   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Generate Random│
│ • Get Seed      │
│ • Create RNG    │
│ • Select Range  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Select Winner   │
│ • Cumulative    │
│ • Weight Check  │
│ • Remove Winner │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ More Winners?   │
└─────────┬───────┘
          │
          ├─ Yes ──┐
          │        │
          ▼        │
┌─────────────────┐│
│ Update Weights  ││
│ • Subtract      ││
│ • Recalculate   ││
└─────────┬───────┘│
          │        │
          └────────┘
          │
          ▼
┌─────────────────┐
│ Return Results  │
│ • Winners List  │
│ • Total Count   │
│ • Total Weight  │
└─────────────────┘
```

## Batch Processing Flow

```
┌─────────────────┐
│ Large Participant│
│     List        │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Split into      │
│ Chunks (1000)   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Process Each    │
│ Chunk           │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Execute Raffle  │
│ Algorithm       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Store Results   │
│ for Chunk       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ More Chunks?    │
└─────────┬───────┘
          │
          ├─ Yes ──┐
          │        │
          ▼        │
┌─────────────────┐│
│ Next Chunk      ││
└─────────┬───────┘│
          │        │
          └────────┘
          │
          ▼
┌─────────────────┐
│ Aggregate All   │
│ Results         │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Return Combined │
│ Results         │
└─────────────────┘
```

## API Endpoint Flow

```
┌─────────────────┐
│   HTTP Request  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Route Handler   │
│ • Parse JSON    │
│ • Validate      │
│ • Extract Params│
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ NEAR Connection │
│ • Initialize    │
│ • Get Account   │
│ • Create Contract│
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Contract Call   │
│ • Method Name   │
│ • Parameters    │
│ • Gas Limit     │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Process Result  │
│ • Parse Response│
│ • Format JSON   │
│ • Add Metadata  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ HTTP Response   │
│ • Status Code   │
│ • JSON Body     │
│ • Headers       │
└─────────────────┘
```

## Error Handling Flow

```
┌─────────────────┐
│   Request       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Input Validation│
└─────────┬───────┘
          │
          ├─ Invalid ──┐
          │            │
          ▼            │
┌─────────────────┐    │
│ Return 400      │    │
│ Bad Request     │    │
└─────────────────┘    │
          │            │
          └────────────┘
          │
          ▼
┌─────────────────┐
│ Contract Call   │
└─────────┬───────┘
          │
          ├─ Error ────┐
          │            │
          ▼            │
┌─────────────────┐    │
│ Log Error       │    │
│ Return 500      │    │
│ Server Error    │    │
└─────────────────┘    │
          │            │
          └────────────┘
          │
          ▼
┌─────────────────┐
│ Success Response│
│ Return 200      │
│ with Results    │
└─────────────────┘
```

## Deployment Flow

```
┌─────────────────┐
│   Developer     │
│   Machine       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Build Contract  │
│ • Rust Compile  │
│ • WASM Output   │
│ • Optimize      │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Deploy to NEAR  │
│ • Upload WASM   │
│ • Initialize    │
│ • Set Account   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Build API       │
│ • Install Deps  │
│ • Configure     │
│ • Start Server  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Test System     │
│ • Health Check  │
│ • API Tests     │
│ • Contract Tests│
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Production      │
│ Ready           │
└─────────────────┘
```

## Security Flow

```
┌─────────────────┐
│   Input Data    │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ API Validation  │
│ • Type Check    │
│ • Range Check   │
│ • Format Check  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Contract        │
│ Validation      │
│ • Duplicate     │
│ • Zero Weight   │
│ • Bounds Check  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Random Seed     │
│ Generation      │
│ • Blockchain    │
│ • Cryptographically│
│   Secure        │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Secure          │
│ Processing      │
│ • No State      │
│ • Gas Optimized │
│ • Immutable     │
└─────────────────┘
```

## Game Type Decision Tree

```
┌─────────────────┐
│   Game Type?    │
└─────────┬───────┘
          │
          ├─ Lottery ──┐
          │            │
          ├─ Raffle ───┤
          │            │
          ├─ Dice ─────┤
          │            │
          ├─ Cards ────┤
          │            │
          └─ Custom ───┤
                       │
                       ▼
┌─────────────────┐
│ Configure Game  │
│ • Max Players   │
│ • Allow Weights │
│ • Custom Rules  │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Execute Game    │
│ Logic          │
└─────────────────┘
```

## Performance Monitoring Flow

```
┌─────────────────┐
│   Request       │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Start Timer     │
│ • Record Start  │
│ • Log Request   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Process Request │
│ • API Logic     │
│ • Contract Call │
│ • Network I/O   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ End Timer       │
│ • Calculate     │
│   Duration      │
│ • Log Metrics   │
└─────────┬───────┘
          │
          ▼
┌─────────────────┐
│ Update Stats    │
│ • Response Time │
│ • Success Rate  │
│ • Error Count   │
└─────────────────┘
```

This flowchart provides a comprehensive visual representation of the Game Randomizer Middleware system, showing all major processes, decision points, and data flows within the architecture.
