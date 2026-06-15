#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    Env,
    String,
};

#[contract]
pub struct VotingContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub title: String,
    pub yes_votes: u32,
    pub no_votes: u32,
}

#[contracttype]
pub enum DataKey {
    Proposal,
}

#[contractimpl]
impl VotingContract {
    // Tạo đề xuất
    pub fn create_proposal(env: Env, title: String) -> Proposal {
        let proposal = Proposal {
            title,
            yes_votes: 0,
            no_votes: 0,
        };

        env.storage().instance().set(&DataKey::Proposal, &proposal);

        proposal
    }

    // Vote YES
    pub fn vote_yes(env: Env) -> Proposal {
        let mut proposal: Proposal = env
            .storage()
            .instance()
            .get(&DataKey::Proposal)
            .unwrap_or(Proposal {
                title: String::from_str(&env, "Default Proposal"),
                yes_votes: 0,
                no_votes: 0,
            });

        proposal.yes_votes += 1;

        env.storage().instance().set(&DataKey::Proposal, &proposal);

        proposal
    }

    // Vote NO
    pub fn vote_no(env: Env) -> Proposal {
        let mut proposal: Proposal = env
            .storage()
            .instance()
            .get(&DataKey::Proposal)
            .unwrap_or(Proposal {
                title: String::from_str(&env, "Default Proposal"),
                yes_votes: 0,
                no_votes: 0,
            });

        proposal.no_votes += 1;

        env.storage().instance().set(&DataKey::Proposal, &proposal);

        proposal
    }

    // Xem kết quả
    pub fn get_proposal(env: Env) -> Proposal {
        env.storage()
            .instance()
            .get(&DataKey::Proposal)
            .unwrap_or(Proposal {
                title: String::from_str(&env, "No Proposal Yet"),
                yes_votes: 0,
                no_votes: 0,
            })
    }
}