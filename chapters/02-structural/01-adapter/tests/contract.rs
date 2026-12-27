#[path = "fixtures/02_adapter.rs"]
mod after_adapter;
#[path = "fixtures/01_direct.rs"]
mod before_adapter;
use adapter::PaymentProcessor;

type AdapterExample = fn(u64, adapter::LegacyGateway) -> Result<(), adapter::PaymentError>;

#[test]
fn adapter_translates_success_and_errors() {
    let gateway = adapter::LegacyGateway::new(false);
    let adapted = adapter::LegacyAdapter::new(gateway);
    assert_eq!(adapted.charge(250), Ok(()));
    assert_eq!(adapted.charge(0), Err(adapter::PaymentError::InvalidAmount));
    assert_eq!(
        adapted.charge(u64::MAX),
        Err(adapter::PaymentError::InvalidAmount)
    );
    assert_eq!(
        adapter::LegacyAdapter::new(adapter::LegacyGateway::new(true)).charge(250),
        Err(adapter::PaymentError::Declined)
    );
    assert_eq!(
        adapter::LegacyAdapter::new(adapter::LegacyGateway::offline()).charge(250),
        Err(adapter::PaymentError::Unavailable)
    );
    let examples: [AdapterExample; 2] = [before_adapter::charge, after_adapter::charge];
    for charge in examples {
        assert_eq!(charge(250, adapter::LegacyGateway::new(false)), Ok(()));
        assert_eq!(
            charge(0, adapter::LegacyGateway::new(false)),
            Err(adapter::PaymentError::InvalidAmount)
        );
        assert_eq!(
            charge(u64::MAX, adapter::LegacyGateway::new(false)),
            Err(adapter::PaymentError::InvalidAmount)
        );
        assert_eq!(
            charge(250, adapter::LegacyGateway::new(true)),
            Err(adapter::PaymentError::Declined)
        );
        assert_eq!(
            charge(250, adapter::LegacyGateway::offline()),
            Err(adapter::PaymentError::Unavailable)
        );
    }
}

#[test]
fn adapter_generic_and_trait_object_callers_preserve_identical_errors() {
    fn generic<P: PaymentProcessor>(
        processor: &P,
        amount: u64,
    ) -> Result<(), adapter::PaymentError> {
        processor.charge(amount)
    }
    fn dynamic(processor: &dyn PaymentProcessor, amount: u64) -> Result<(), adapter::PaymentError> {
        processor.charge(amount)
    }
    for (gateway, amount, expected) in [
        (adapter::LegacyGateway::new(false), 250, Ok(())),
        (
            adapter::LegacyGateway::new(false),
            0,
            Err(adapter::PaymentError::InvalidAmount),
        ),
        (
            adapter::LegacyGateway::new(false),
            u64::MAX,
            Err(adapter::PaymentError::InvalidAmount),
        ),
        (
            adapter::LegacyGateway::new(true),
            250,
            Err(adapter::PaymentError::Declined),
        ),
        (
            adapter::LegacyGateway::offline(),
            250,
            Err(adapter::PaymentError::Unavailable),
        ),
    ] {
        let processor = adapter::LegacyAdapter::new(gateway);
        assert_eq!(generic(&processor, amount), expected);
        assert_eq!(dynamic(&processor, amount), expected);
    }
}
