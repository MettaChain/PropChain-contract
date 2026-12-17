# Contract address schema

How deployed addresses are recorded and read. There are three record formats, and they are not synchronised.

## 1. `scripts/deploy.sh` records

One file per contract: `deployments/<network>/<contract-dir>.json`, for networks `local`, `westend`, `rococo`, `polkadot`.

```json
{
    "network": "local",
    "contract": "lib",
    "address": "5F...",
    "codeHash": "0x...",
    "deployedAt": "2026-01-01T00:00:00Z",
    "deployedBy": "//Alice"
}
```

`deployedBy` holds the value of `SURI`. **With a real seed phrase these files contain the secret**: do not commit or share them, and check backups made by `scripts/backup.sh`.

Consumers: `deploy.sh --list`, `--verify` and `--rollback` (backups under `deployments/backups/`), and [`playground.sh`](../scripts/playground.sh), which reads `address` and prompts if the file is missing. `deploy_access_control.sh` writes `access_control.json` in the same folder.

## 2. Extension deployment registry

[`deployment-tracker.sh`](../contract-extensions/scripts/deployment-tracker.sh) keeps `deployment-registry.json`, mapping network, then contract, to `address`, `version`, `deployed_at` and optional `code_hash`.

```bash
contract-extensions/scripts/deployment-tracker.sh add local lib <ADDRESS> --version 1.0.0
contract-extensions/scripts/deployment-tracker.sh list local
contract-extensions/scripts/deployment-tracker.sh validate local
```

## 3. Orchestrated deploys

[`deploy-orchestrated.sh`](../contract-extensions/scripts/deploy-orchestrated.sh) writes `deployed-<network>.json` (override with `--output`).

## Rules

- An address is only meaningful with its network. Never copy one across chains.
- After a `deploy.sh` run, register the address in the tracker if extension tooling needs it.
- Behind a [proxy](Contract_Upgrade_Strategy.md), clients should record which address they call: the proxy or the implementation.
- On-chain wiring (for example `set_compliance_registry`) stores addresses in contract state and must be updated after a redeploy.
