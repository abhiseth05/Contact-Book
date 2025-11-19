# Contact Book

## Project Description
The Contact Book contract enables users to store and manage contact information on the Stellar blockchain. It allows associating names with contact details, creating a permanent and secure address book. This provides a decentralized way to maintain contact information that cannot be lost or accidentally deleted. The contract uses minimal storage to keep costs affordable.

This contract is perfect for individuals, businesses, or organizations that want to maintain a permanent address book. By storing contacts on the blockchain, you create a secure backup that cannot be lost even if your device is lost or damaged. The contract is ideal for personal contacts, business directories, customer databases, or any scenario where you want to preserve contact information permanently and access it from anywhere.

**Key Benefits:**
- **Permanent Storage**: Contacts are stored permanently on the blockchain
- **No Data Loss**: Contact information cannot be lost or accidentally deleted
- **Secure Backup**: Permanent backup even if device is lost
- **Global Access**: Access contacts from any device or location
- **Decentralized**: No dependency on a central server or service
- **Cost-Effective**: Affordable storage for maintaining contact databases

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CARHJOXSQ35HDLDGA2ISNJUY73BVGLM7R7W34XTK3NTNWYLZM3YI4NDE`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CARHJOXSQ35HDLDGA2ISNJUY73BVGLM7R7W34XTK3NTNWYLZM3YI4NDE](https://stellar.expert/explorer/testnet/contract/CARHJOXSQ35HDLDGA2ISNJUY73BVGLM7R7W34XTK3NTNWYLZM3YI4NDE)

## Features
- Simple getter function to retrieve contact information
- Simple setter function to add contacts
- Basic storage model using name-to-info mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-30.wasm \
  --source-account alice \
  --network testnet \
  --alias project-30
```


