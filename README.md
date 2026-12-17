# PropChain Smart Contracts

> 🏠 **Decentralized Real Estate Infrastructure** | Rust-based smart contracts for blockchain-powered property transactions

PropChain Smart Contracts is a production-grade Rust-based smart contract system that enables the tokenization and trading of real estate assets through blockchain technology. Our contracts provide the core functionality needed to build decentralized real estate platforms, including property ownership, secure transfers, and escrow services.

Built with Rust and ink! for Substrate/Polkadot ecosystem, these smart contracts serve as the foundation for Web3 real estate applications, enabling developers to create platforms where physical properties can be represented as digital assets and traded seamlessly using cryptocurrency.

## 🚀 Features

### Core Capabilities

- **🏠 Asset Tokenization**: Transform physical real estate properties into tradable NFTs with legal compliance
- **💰 Secure Transfers**: Multi-signature property transfers with escrow protection
- **🔗 Property Registry**: On-chain property ownership registry with metadata storage
- **📊 Fractional Ownership**: Enable partial ownership and investment pooling
- **🔐 Access Control**: Role-based permissions for property owners, agents, and regulators
- **💾 On-chain Storage**: Decentralized storage for property documents and metadata

### Advanced Features

- **⛓️ Cross-Chain Compatibility**: Designed for Substrate/Polkadot ecosystem with EVM compatibility
- **📈 Property Valuation**: On-chain valuation oracle integration for real-time pricing
- **🔍 Property Discovery**: Efficient on-chain search and filtering capabilities
- **📱 Mobile Integration**: Lightweight contract interfaces for mobile dApps
- **🛡️ Security First**: Formal verification and comprehensive audit coverage
- **📅 Tax Compliance**: Automated tax calculation, payments, and deadline notifications

## 👥 Target Audience

This smart contract system is designed for:

- **Real Estate Tech Companies** building blockchain-based property platforms
- **Property Investment Firms** seeking fractional ownership solutions
- **Blockchain Developers** creating DeFi real estate applications on Substrate
- **Real Estate Agencies** modernizing their transaction infrastructure
- **FinTech Startups** integrating real estate into their crypto ecosystems

## 🛠️ Quick Start

### Prerequisites

Ensure you have the following installed:

- **Rust** 1.70+ (stable toolchain)
- **ink! CLI** for smart contract development
- **Substrate Node** for local testing
- **Git** version control

### Installation

```bash
# 1. Clone the repository
git clone https://github.com/MettaChain/PropChain-contract.git
cd PropChain-contract

# 2. Run automated setup
./scripts/setup.sh

# 3. Start local development environment
docker-compose up -d

# 4. Build the contracts
./scripts/build.sh --release

# 5. Run tests
./scripts/test.sh

# 6. Deploy locally (optional)
./scripts/deploy.sh --network local
```

The contracts will be compiled and ready for deployment to Substrate-based networks.

## 🚀 Development & Deployment

### Development Environment

```bash
./scripts/build.sh        # Build contracts in debug mode
./scripts/test.sh         # Run unit tests
cargo test                 # Run all tests including integration
```

### Production Deployment

```bash
./scripts/build.sh --release  # Build optimized contracts
./scripts/deploy.sh --network westend  # Deploy to testnet
./scripts/deploy.sh --network polkadot  # Deploy to mainnet
```

### Build and Test Command Matrix

`contracts/`, `tests/`, `security-audit/` and `economic-models/` form the root Cargo workspace. Crates under `contract-extensions/` are **not** members of it, so `cargo test --workspace` does not run them.

| Goal | Command (from the repository root) |
|------|------------------------------------|
| Test the whole workspace | `cargo test --workspace` |
| Test one core contract | `cargo test -p propchain-lending` (use the `name` in that crate's `Cargo.toml`) |
| Integration tests | `cargo test -p propchain-tests` |
| Build one contract to Wasm | `cargo contract build --release --manifest-path contracts/lib/Cargo.toml` |
| Test one extension contract | `cargo test --manifest-path contract-extensions/contracts/<name>/Cargo.toml` |
| Build one extension to Wasm | `cargo contract build --release --manifest-path contract-extensions/contracts/<name>/Cargo.toml` |
| Test an extension test crate or tool | `cargo test --manifest-path contract-extensions/<tests or tools>/<name>/Cargo.toml` |

An extension command only works when that crate's `Cargo.toml` declares its own `[workspace]`; otherwise Cargo reports that the package "believes it's in a workspace when it's not". See the [extensions catalog](contract-extensions/README.md). The toolchain is pinned to nightly by `rust-toolchain.toml`. These commands were derived from the manifests and have not all been run.

### Testing Suite

```bash
./scripts/test.sh                      # Run all tests
./scripts/test.sh --coverage           # Run with coverage
./scripts/e2e-test.sh                  # Run E2E tests

# Load Testing (Performance Validation)
./scripts/load_test.sh full            # Run full load test suite (no argument shows help)
bash scripts/load_test.test.sh         # Smoke-test the load test entrypoints (no compile)
bash scripts/test.test.sh              # Smoke-test scripts/test.sh (no compile)
cargo test --package propchain-tests load_test_concurrent_registration_light --release  # Quick validation
cargo test --package propchain-tests stress_test_mass_registration --release  # Stress test
```

For comprehensive load testing documentation, see [Load Testing Guide](docs/LOAD_TESTING_GUIDE.md).

## 🌐 Network Configuration

### Supported Blockchains

- **Polkadot** (Mainnet, Westend Testnet)
- **Kusama** (Mainnet)
- **Substrate-based Parachains** (Custom networks)
- **Local Development** (Substrate Node)

### Environment Configuration

```env
# Network
NETWORK=westend
NODE_URL=ws://localhost:9944

# Contract
CONTRACT_ACCOUNT=5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY
SURI=//Alice

# Build
BUILD_MODE=debug
TARGET=wasm32-unknown-unknown
```

## 📚 Documentation & Resources

### 🏗️ Architecture Documentation (NEW!)

- **[📐 Architecture Overview](./ARCHITECTURE.md)** - **START HERE** — system diagram, contract map, sequence diagrams, design principles
- **[📋 Architecture Index](./docs/ARCHITECTURE_INDEX.md)** - Complete guide to all architecture docs
- **[🌐 System Architecture Overview](./docs/SYSTEM_ARCHITECTURE_OVERVIEW.md)** - High-level system design and components
- **[🔗 Component Interaction Diagrams](./docs/COMPONENT_INTERACTION_DIAGRAMS.md)** - Detailed interaction sequences
- **[🔍 Interactive Diagram Explorer](./docs/interactive-diagrams/index.html)** - Clickable, explorable SVG visualizations
- **[📐 Architectural Principles](./docs/ARCHITECTURAL_PRINCIPLES.md)** - Design philosophy and decisions
- **[📝 Documentation Maintenance](./docs/ARCHITECTURE_DOCUMENTATION_MAINTENANCE.md)** - How we keep docs current

### Contract Documentation

- **[📖 Contract API](./docs/contracts.md)** - Complete contract interface documentation
- **[🔬 API Reference](https://mettachain.github.io/PropChain-contract/docs/propchain_traits/)** - Auto-generated rustdoc from contract trait definitions
- **[🔗 Integration Guide](./docs/integration.md)** - How to integrate with frontend applications
- **[🚀 Deployment Guide](./docs/deployment.md)** - Contract deployment best practices
- **[🏗️ Architecture](./docs/architecture.md)** - Contract design and technical architecture

### Frontend SDK

- **[📦 Frontend SDK](./sdk/frontend/)** - TypeScript SDK for dApp integration
- **[📖 Frontend SDK Guide](./docs/FRONTEND_SDK_GUIDE.md)** - Comprehensive usage guide with API reference
- **[💻 Example React App](./sdk/frontend/examples/react-app/)** - Working Vite + React example

### Development Documentation

- **[🛠️ Development Setup](./DEVELOPMENT.md)** - Complete development environment setup
- **[📋 Contributing Guide](./CONTRIBUTING.md)** - How to contribute effectively
- **[🎓 Tutorials](./docs/tutorials/)** - Step-by-step integration tutorials

### Repository Structure

```
PropChain-contract/
├── 📁 contracts/           # Main smart contract source code
│   ├── 📁 lib/            # Contract logic and implementations
│   ├── 📁 traits/         # Shared trait definitions
│   └── 📁 tests/          # Contract unit tests
├── 📁 sdk/                # SDK packages
│   ├── 📁 frontend/      # TypeScript SDK for dApp integration
│   │   ├── 📁 src/       # SDK source (types, clients, utils)
│   │   ├── 📁 __tests__/ # Unit and integration tests
│   │   └── 📁 examples/  # Example React application
│   └── 📁 mobile/        # Mobile SDK (React Native, Flutter)
├── 📁 scripts/            # Deployment and utility scripts
├── 📁 tests/              # Integration and E2E tests
├── 📁 docs/               # Comprehensive documentation
├── 📁 .github/            # CI/CD workflows and issue templates
├── 🐳 docker-compose.yml  # Local development stack
└── 📦 Cargo.toml          # Rust project configuration
```

## 🛠️ Technology Stack

### Smart Contract Development

- **🦀 Language**: Rust - Memory safety and performance
- **⚡ Framework**: ink! - Substrate smart contract framework
- **⛓️ Platform**: Substrate/Polkadot - Enterprise blockchain framework
- **🔗 WASM**: WebAssembly compilation for blockchain deployment

### Development Tools

- **🛠️ Build**: Cargo - Rust package manager and build system
- **🧪 Testing**: Built-in Rust testing framework + ink! testing
- **📖 Documentation**: rustdoc - Auto-generated documentation
- **🔄 CI/CD**: GitHub Actions - Automated testing and deployment

### Blockchain Infrastructure

- **⛓️ Networks**: Polkadot, Kusama, Substrate parachains
- **🔐 Wallets**: Polkadot.js, Substrate-native wallets
- **📊 Oracles**: Chainlink, Substrate price feeds
- **🔍 Explorers**: Subscan, Polkadot.js explorer

### Security & Verification

- **🛡️ Security**: Formal verification with cargo-contract
- **🔍 Auditing**: Comprehensive security audit process
- **📋 Standards**: ERC-721/1155 compatibility layers
- **🧪 Testing**: Property-based testing with proptest

## 🏆 Project Status

### ✅ Completed Features

- [x] Property Registry Contract
- [x] Escrow System
- [x] Token Contract (ERC-721 compatible)
- [x] Access Control System
- [x] Development Environment
- [x] CI/CD Pipeline
- [x] Comprehensive Testing
- [x] Documentation

### 🚧 In Progress

- [ ] Oracle Integration
- [ ] Cross-chain Bridge
- [ ] Mobile SDK
- [ ] Advanced Analytics

### ✅ Recently Completed

- [x] Frontend SDK with TypeScript support
- [x] Example React frontend application
- [x] Frontend integration testing
- [x] Frontend SDK documentation

### 📋 Planned Features

- [ ] Governance System
- [ ] Insurance Integration
- [ ] Mortgage Lending Protocol
- [ ] Property Marketplace

## 🤝 Contributing

We welcome contributions! Please read our [Contributing Guide](./CONTRIBUTING.md) to get started.

**Quick contribution steps:**

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Run tests (`./scripts/test.sh`)
4. Commit your changes (`git commit -m 'Add amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

## 📄 License

This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for complete details.

## 🤝 Support & Community

### Get Help

- **🐛 Report Issues**: [GitHub Issues](https://github.com/MettaChain/PropChain-contract/issues)
- **📧 Email Support**: contracts@propchain.io
- **📖 Documentation**: [docs.propchain.io](https://docs.propchain.io)
- **💬 Discord**: [PropChain Community](https://discord.gg/propchain)

### Additional Resources

- **[🌐 Frontend Application](https://github.com/MettaChain/PropChain-FrontEnd)** - Client-side React/Next.js application
- **[🔒 Security Audits](./audits/)** - Third-party security audit reports
- **[📊 Performance Metrics](./docs/performance.md)** - Benchmarks and optimization guides

---

<div align="center">

**⭐ Star this repository if it helped you!**

Made with ❤️ by the PropChain Team

</div>
