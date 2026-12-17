# Security Policy

## Reporting a vulnerability

MettaChain PropChain-contract values the security of our smart contracts. **Do not open a public issue or pull request for a vulnerability.**

Email `security@propchain.org` with:

1. The affected contract, message and commit.
2. Step-by-step instructions or a proof of concept.
3. The impact you expect.

Never include private keys or seed phrases.

## Response targets

| Stage | Target |
|-------|--------|
| Acknowledgement | within 48 hours |
| Initial assessment and severity | within 5 business days |
| Status updates | at least weekly until resolved |
| Fix or mitigation plan, critical and high | within 14 days of assessment |

Please give us the chance to respond and ship a fix before public disclosure.

## Supported contracts

Only the current `main` branch is supported.

| Scope | Paths |
|-------|-------|
| In scope | `contracts/bridge`, `contracts/lending`, `contracts/oracle`, `contracts/property-management`, `contracts/traits` |
| Also accepted | other contracts in the root workspace, including `contracts/lib`, `contracts/proxy` and `contracts/compliance_registry` |
| Best effort | `contract-extensions/`; many are minimal, unaudited implementations |

## Related

- [Contributing: required checks](CONTRIBUTING.md#required-checks-before-opening-a-pull-request)
- [Architecture](ARCHITECTURE.md)
