use behavioral::chain;

#[test]
fn chain_rejection_skips_later_handlers_and_all_pass_is_unhandled() {
    use chain::{ChainError, Handler, Request, RequestChain, Response};
    struct Reject;
    impl Handler for Reject {
        fn handle(&self, _: &Request) -> Result<Response, ChainError> {
            Err(ChainError::Rejected)
        }
    }
    struct Unreachable;
    impl Handler for Unreachable {
        fn handle(&self, _: &Request) -> Result<Response, ChainError> {
            panic!("ran after rejection")
        }
    }
    struct Pass;
    impl Handler for Pass {
        fn handle(&self, _: &Request) -> Result<Response, ChainError> {
            Err(ChainError::Continue)
        }
    }
    let request = Request("key".into());
    let mut chain = RequestChain::new();
    assert_eq!(chain.handle(&request), Err(ChainError::Unhandled));
    chain.push(Pass);
    assert_eq!(chain.handle(&request), Err(ChainError::Unhandled));
    chain.push(Reject);
    chain.push(Unreachable);
    assert_eq!(chain.handle(&request), Err(ChainError::Rejected));
}
