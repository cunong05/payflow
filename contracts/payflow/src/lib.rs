// PayFlow — streaming payroll on Stellar Soroban.
//
// Employer creates a stream (token, amount, start, end, payee). Funds vest
// linearly per second; the payee withdraws vested funds anytime; the employer
// can cancel, paying out the payee's vested share first.

#![no_std]
#[cfg(any(test, feature = "testutils"))]
extern crate std;

// PayFlow — streaming payroll on Stellar Soroban.
//
// Employer creates a stream (token, amount, start, end, payee). Funds vest
// linearly per second; the payee withdraws vested funds anytime; the employer
// can cancel, paying out the payee's vested share first.

use soroban_sdk::{
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype,
    token::Client as TokenClient, Address, Env,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stream {
    pub employer: Address,
    pub payee: Address,
    pub token: Address,
    /// Total deposited amount for this stream.
    pub amount: i128,
    /// Amount already withdrawn by the payee (or paid out on cancel).
    pub withdrawn: i128,
    pub start: u64,
    pub end: u64,
    pub canceled: bool,
}

#[contracttype]
pub enum DataKey {
    /// Next stream id.
    NextId,
    /// id -> Stream
    Stream(u64),
}

#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    StreamNotFound = 1,
    AmountMustBePositive = 2,
    StartMustBeBeforeEnd = 3,
    NotPayee = 4,
    NotEmployer = 5,
    StreamCanceled = 6,
    NothingVested = 7,
    AmountExceedsVested = 8,
    StreamAlreadyEnded = 9,
    Overflow = 10,
}

#[contractevent]
pub struct StreamCreated {
    pub stream_id: u64,
    pub employer: Address,
    pub payee: Address,
    pub token: Address,
    pub amount: i128,
    pub start: u64,
    pub end: u64,
}

#[contractevent]
pub struct Withdrawn {
    pub stream_id: u64,
    pub payee: Address,
    pub amount: i128,
}

#[contractevent]
pub struct StreamCanceled {
    pub stream_id: u64,
    pub employer: Address,
    /// Vested amount paid out to the payee at cancel time.
    pub payee_amount: i128,
    /// Remaining funds returned to the employer.
    pub refunded_amount: i128,
}

#[contractevent]
pub struct ToppedUp {
    pub stream_id: u64,
    pub employer: Address,
    pub amount: i128,
}

#[contract]
pub struct PayFlow;

#[contractimpl]
impl PayFlow {
    /// Create a stream: transfer `amount` of `token` from the employer into
    /// escrow and start vesting linearly from `start` to `end`.
    pub fn create_stream(
        env: Env,
        employer: Address,
        payee: Address,
        token: Address,
        amount: i128,
        start: u64,
        end: u64,
    ) -> Result<u64, Error> {
        employer.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        if start >= end {
            return Err(Error::StartMustBeBeforeEnd);
        }

        // Escrow the full amount from the employer.
        TokenClient::new(&env, &token).transfer(&employer, &env.current_contract_address(), &amount);

        let id = Self::next_id(&env);
        let stream = Stream {
            employer: employer.clone(),
            payee: payee.clone(),
            token: token.clone(),
            amount,
            withdrawn: 0,
            start,
            end,
            canceled: false,
        };
        env.storage().persistent().set(&DataKey::Stream(id), &stream);

        StreamCreated {
            stream_id: id,
            employer,
            payee,
            token,
            amount,
            start,
            end,
        }.publish(&env);

        Ok(id)
    }

    /// Add more funds to an existing, active stream owned by the employer.
    pub fn top_up(env: Env, employer: Address, stream_id: u64, amount: i128) -> Result<(), Error> {
        employer.require_auth();
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        let mut stream = Self::get_stream(env.clone(), stream_id)?;
        if stream.employer != employer {
            return Err(Error::NotEmployer);
        }
        if stream.canceled || env.ledger().timestamp() >= stream.end {
            return Err(Error::StreamAlreadyEnded);
        }
        TokenClient::new(&env, &stream.token)
            .transfer(&employer, &env.current_contract_address(), &amount);
        stream.amount = stream
            .amount
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);

        ToppedUp { stream_id, employer, amount }.publish(&env);
        Ok(())
    }

    /// Payee withdraws up to the vested (unclaimed) amount.
    pub fn withdraw(env: Env, payee: Address, stream_id: u64, amount: i128) -> Result<(), Error> {
        payee.require_auth();
        let mut stream = Self::get_stream(env.clone(), stream_id)?;
        if stream.payee != payee {
            return Err(Error::NotPayee);
        }
        if stream.canceled {
            return Err(Error::StreamCanceled);
        }
        let vested = Self::vested_of(&env, &stream);
        let claimable = vested
            .checked_sub(stream.withdrawn)
            .ok_or(Error::Overflow)?;
        if amount <= 0 {
            return Err(Error::AmountMustBePositive);
        }
        if amount > claimable {
            return Err(Error::AmountExceedsVested);
        }

        stream.withdrawn = stream
            .withdrawn
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);

        TokenClient::new(&env, &stream.token).transfer(
            &env.current_contract_address(),
            &payee,
            &amount,
        );

        Withdrawn { stream_id, payee, amount }.publish(&env);
        Ok(())
    }

    /// Employer cancels: payee receives the vested-but-unclaimed share, the
    /// rest is refunded to the employer. Stream becomes inactive.
    pub fn cancel(env: Env, employer: Address, stream_id: u64) -> Result<(), Error> {
        employer.require_auth();
        let mut stream = Self::get_stream(env.clone(), stream_id)?;
        if stream.employer != employer {
            return Err(Error::NotEmployer);
        }
        if stream.canceled {
            return Err(Error::StreamCanceled);
        }

        let vested = Self::vested_of(&env, &stream);
        let payee_amount = vested
            .checked_sub(stream.withdrawn)
            .ok_or(Error::Overflow)?;
        let refunded = stream
            .amount
            .checked_sub(vested)
            .ok_or(Error::Overflow)?;
        stream.canceled = true;
        // Mark the vested share as paid out so nothing remains claimable.
        stream.withdrawn = vested;
        env.storage().persistent().set(&DataKey::Stream(stream_id), &stream);

        let token = TokenClient::new(&env, &stream.token);
        let ca = env.current_contract_address();
        if payee_amount > 0 {
            token.transfer(&ca, &stream.payee, &payee_amount);
        }
        if refunded > 0 {
            token.transfer(&ca, &stream.employer, &refunded);
        }

        StreamCanceled { stream_id, employer, payee_amount, refunded_amount: refunded }
            .publish(&env);
        Ok(())
    }

    /// View a stream's full state.
    pub fn get_stream(env: Env, stream_id: u64) -> Result<Stream, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Stream(stream_id))
            .ok_or(Error::StreamNotFound)
    }

    /// Vested (gross) amount at the current timestamp.
    pub fn vested_of_env(env: Env, stream_id: u64) -> Result<i128, Error> {
        let stream = Self::get_stream(env.clone(), stream_id)?;
        Ok(Self::vested_of(&env, &stream))
    }

    /// Amount the payee can withdraw right now.
    pub fn claimable_of(env: Env, stream_id: u64) -> Result<i128, Error> {
        let stream = Self::get_stream(env.clone(), stream_id)?;
        let vested = Self::vested_of(&env, &stream);
        vested
            .checked_sub(stream.withdrawn)
            .ok_or(Error::Overflow)
    }

    // ---- internals ----

    fn next_id(env: &Env) -> u64 {
        let id: u64 = env.storage().persistent().get(&DataKey::NextId).unwrap_or(1);
        env.storage()
            .persistent()
            .set(&DataKey::NextId, &(id.checked_add(1).unwrap_or(u64::MAX)));
        id
    }

    /// Linear vesting: amount * elapsed / duration, floored at start, capped
    /// at end. Uses i128 checked math; duration fits i128 (timestamps are u64).
    fn vested_of(env: &Env, stream: &Stream) -> i128 {
        let now = env.ledger().timestamp();
        if now <= stream.start {
            return 0;
        }
        if now >= stream.end {
            return stream.amount;
        }
        let elapsed = (now - stream.start) as i128;
        let duration = (stream.end - stream.start) as i128;
        stream
            .amount
            .checked_mul(elapsed)
            .and_then(|v| v.checked_div(duration))
            .unwrap_or(stream.amount)
    }
}

#[cfg(test)]
mod test;
