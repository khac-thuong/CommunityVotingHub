# Community Voting Hub

## Project Title

Community Voting Hub

## Project Description

Community Voting Hub is a decentralized voting platform built on the Soroban smart contract framework of the Stellar blockchain. The platform enables communities, organizations, student groups, and decentralized teams to create a proposal and conduct transparent voting directly on-chain.

By storing voting data on the blockchain, the system provides transparency, public verifiability, and an auditable record of voting activity without relying on centralized vote management.

## Project Vision

The vision of Community Voting Hub is to provide a simple, transparent, and trustless voting mechanism that empowers communities to make collective decisions securely.

Traditional voting systems often rely on centralized platforms that may lack transparency. Community Voting Hub leverages blockchain technology to make voting results publicly accessible and independently verifiable by all participants.

## Key Features

* **Proposal Creation:** Create a proposal for community voting.
* **Yes/No Voting:** Users can vote in favor of or against the active proposal.
* **Transparent Results:** Voting results are stored on-chain and can be viewed by anyone.
* **On-Chain Storage:** Proposal information and vote counts are maintained directly within the smart contract storage.
* **Real-Time Vote Tracking:** Vote totals update automatically after each vote.
* **Simple Governance Model:** Provides a foundation for decentralized governance applications.

## Usage Instructions

1. **Create Proposal:** Create a proposal by providing a title.
2. **Vote Yes:** Cast a positive vote for the active proposal.
3. **Vote No:** Cast a negative vote for the active proposal.
4. **View Results:** Retrieve the proposal and current voting statistics.
5. **Analyze Outcome:** Compare YES and NO vote counts to determine community sentiment.

## Example Workflow

1. Create a proposal:

```text
"Should the community organize a Blockchain Workshop?"
```

2. Community members vote:

```text
YES
YES
NO
YES
```

3. Query the proposal:

```json
{
  "title": "Should the community organize a Blockchain Workshop?",
  "yes_votes": 3,
  "no_votes": 1
}
```

## Current Limitations

* Supports only one active proposal at a time.
* Does not restrict duplicate voting.
* Does not include wallet authentication.
* Does not support voting deadlines.
* Does not support multiple simultaneous proposals.

## Future Scope

* **Wallet-Based Authentication:** Restrict voting to verified wallet holders.
* **One Vote Per Wallet:** Prevent duplicate voting by the same user.
* **Multiple Proposals:** Support multiple active proposals simultaneously.
* **Voting Deadlines:** Add start and end times for voting sessions.
* **Percentage Analytics:** Display vote percentages and participation rates.
* **Proposal Categories:** Organize proposals by topic or governance area.
* **DAO Integration:** Extend the platform into a full decentralized governance system.
* **Web Dashboard:** Build a user-friendly interface for proposal management and voting.

## Technology Stack

* Rust programming language.
* Soroban SDK (v25).
* Stellar Soroban smart contracts.
* On-chain storage for voting data.

## Smart Contract Functions

### create_proposal(title)

Creates a new proposal with an initial vote count of zero.

### vote_yes()

Increments the number of YES votes.

### vote_no()

Increments the number of NO votes.

### get_proposal()

Returns the proposal title and current vote counts.

## Contribution

Contributions are welcome from blockchain developers, governance researchers, and open-source contributors. Fork the repository, improve the voting logic, and submit pull requests to help expand the platform.

## License

This project is licensed under the MIT License.

### Contract Detail

ID: CA52QCACVJ7D6DQZLEB5FED3ME3MZKCHLTE7IPPKQNWQUD4FYEEK3CUM

(https://i.ibb.co/BV9sgkFD/screenshot-1781537071.png)
