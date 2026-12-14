    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger as LedgerEnv, LedgerInfo, MockAuth, MockAuthInvoke};
    use crate::{Error, PayFlow};
    use soroban_sdk::{
        token::{StellarAssetClient, TokenClient},
        Address, Env,
    };

    fn setup() -> (
        Env,
        Address, // contract
        Address, // token
        Address, // employer
        Address, // payee
    ) {
        let env = Env::default();
        let contract_id = env.register(PayFlow, ());
        env.mock_all_auths();
        let issuer = Address::generate(&env);
        let token = env.register_stellar_asset_contract_v2(issuer.clone());
        let token_admin = StellarAssetClient::new(&env, &token.address());
        let employer = Address::generate(&env);
        let payee = Address::generate(&env);
        token_admin.mint(&employer, &(1_000_000_000_000_000_000_000_000i128)); // 1e24
        env.ledger().with_mut(|li| {
            li.timestamp = 10_000;
            li.sequence_number += 10;
        });
        (env, contract_id, token.address(), employer, payee)
    }

    fn create(
        env: &Env,
        c: &Address,
        token: &Address,
        employer: &Address,
        payee: &Address,
        amount: i128,
        start: u64,
        end: u64,
    ) -> u64 {
        env.as_contract(c, || {
            PayFlow::create_stream(
                env.clone(),
                employer.clone(),
                payee.clone(),
                token.clone(),
                amount,
                start,
                end,
            )
        })
        .unwrap()
    }

    #[test]
    fn test_create_stream_ok() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 1_000, 10_000, 20_000);
        assert_eq!(id, 1);
        let s = env.as_contract(&c, || PayFlow::get_stream(env.clone(), id)).unwrap();
        assert_eq!(s.employer, employer);
        assert_eq!(s.payee, payee);
        assert_eq!(s.amount, 1_000);
        assert_eq!(s.withdrawn, 0);
        assert!(!s.canceled);
        // escrow: contract now holds 1000
        assert_eq!(TokenClient::new(&env, &token).balance(&c), 1_000);
        // next id advanced
        let id2 = create(&env, &c, &token, &employer, &payee, 100, 10_000, 20_000);
        assert_eq!(id2, 2);
    }

    #[test]
    fn test_create_stream_rejects_bad_input() {
        let (env, c, token, employer, payee) = setup();
        let e = env
            .as_contract(&c, || {
                PayFlow::create_stream(
                    env.clone(), employer.clone(), payee.clone(), token.clone(), 0, 10_000, 20_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::AmountMustBePositive);
        let e = env
            .as_contract(&c, || {
                PayFlow::create_stream(
                    env.clone(), employer.clone(), payee.clone(), token.clone(), 100, 20_000, 10_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::StartMustBeBeforeEnd);
    }

    #[test]
    fn test_vesting_math() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 10_000, 10_000, 20_000);
        // before start
        assert_eq!(env.as_contract(&c, || PayFlow::vested_of_env(env.clone(), id)).unwrap(), 0);
        // halfway
        env.ledger().with_mut(|li| li.timestamp = 15_000);
        assert_eq!(env.as_contract(&c, || PayFlow::vested_of_env(env.clone(), id)).unwrap(), 5_000);
        // after end
        env.ledger().with_mut(|li| li.timestamp = 30_000);
        assert_eq!(env.as_contract(&c, || PayFlow::vested_of_env(env.clone(), id)).unwrap(), 10_000);
    }

    #[test]
    fn test_withdraw_partial_and_full() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 10_000, 10_000, 20_000);
        env.ledger().with_mut(|li| li.timestamp = 15_000);
        env.as_contract(&c, || {
            PayFlow::withdraw(env.clone(), payee.clone(), id, 4_000)
        })
        .unwrap();
        assert_eq!(TokenClient::new(&env, &token).balance(&payee), 4_000);
        // remaining claimable = 5000-4000
        assert_eq!(env.as_contract(&c, || PayFlow::claimable_of(env.clone(), id)).unwrap(), 1_000);
        // after end, everything
        env.ledger().with_mut(|li| li.timestamp = 25_000);
        env.as_contract(&c, || {
            PayFlow::withdraw(env.clone(), payee.clone(), id, 6_000)
        })
        .unwrap();
        assert_eq!(TokenClient::new(&env, &token).balance(&payee), 10_000);
    }

    #[test]
    fn test_withdraw_rejects_excess_and_non_payee() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 10_000, 10_000, 20_000);
        env.ledger().with_mut(|li| li.timestamp = 15_000);
        let e = env
            .as_contract(&c, || {
                PayFlow::withdraw(env.clone(), payee.clone(), id, 6_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::AmountExceedsVested);
        let stranger = Address::generate(&env);
        let e = env
            .as_contract(&c, || {
                PayFlow::withdraw(env.clone(), stranger.clone(), id, 1_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::NotPayee);
        let e = env
            .as_contract(&c, || {
                PayFlow::withdraw(env.clone(), payee.clone(), id, 0)
            })
            .unwrap_err();
        assert_eq!(e, Error::AmountMustBePositive);
    }

    #[test]
    fn test_cancel_pays_vested_and_refunds_rest() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 10_000, 10_000, 20_000);
        env.ledger().with_mut(|li| li.timestamp = 15_000);
        env.as_contract(&c, || {
            PayFlow::cancel(env.clone(), employer.clone(), id)
        })
        .unwrap();
        // payee got vested half, employer refund other half
        assert_eq!(TokenClient::new(&env, &token).balance(&payee), 5_000);
        assert_eq!(TokenClient::new(&env, &token).balance(&employer), 999_999_999_999_999_999_995_000);
        let s = env.as_contract(&c, || PayFlow::get_stream(env.clone(), id)).unwrap();
        assert!(s.canceled);
        // further withdraw rejected
        let e = env
            .as_contract(&c, || {
                PayFlow::withdraw(env.clone(), payee.clone(), id, 1_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::StreamCanceled);
    }

    #[test]
    fn test_cancel_only_employer() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 1_000, 10_000, 20_000);
        let stranger = Address::generate(&env);
        let e = env
            .as_contract(&c, || PayFlow::cancel(env.clone(), stranger.clone(), id))
            .unwrap_err();
        assert_eq!(e, Error::NotEmployer);
    }

    #[test]
    fn test_top_up() {
        let (env, c, token, employer, payee) = setup();
        let id = create(&env, &c, &token, &employer, &payee, 10_000, 10_000, 20_000);
        env.ledger().with_mut(|li| li.timestamp = 12_000);
        env.as_contract(&c, || {
            PayFlow::top_up(env.clone(), employer.clone(), id, 5_000)
        })
        .unwrap();
        let s = env.as_contract(&c, || PayFlow::get_stream(env.clone(), id)).unwrap();
        assert_eq!(s.amount, 15_000);
        // vested at 12s of 20s over 15000 = 0.25 -> 3750
        assert_eq!(
            env.as_contract(&c, || PayFlow::vested_of_env(env.clone(), id)).unwrap(),
            3_000
        );
        // non-employer rejected
        let e = env
            .as_contract(&c, || {
                PayFlow::top_up(env.clone(), payee.clone(), id, 1_000)
            })
            .unwrap_err();
        assert_eq!(e, Error::NotEmployer);
    }

    #[test]
    fn test_no_overflow_with_large_amount() {
        let (env, c, token, employer, payee) = setup();
        let big: i128 = 900_000_000_000_000_000_000; // ~9e20, far from i128 max
        let id = create(&env, &c, &token, &employer, &payee, big, 10_000, 20_000);
        env.ledger().with_mut(|li| li.timestamp = 15_000);
        assert_eq!(
            env.as_contract(&c, || PayFlow::vested_of_env(env.clone(), id)).unwrap(),
            big / 2
        );
    }
