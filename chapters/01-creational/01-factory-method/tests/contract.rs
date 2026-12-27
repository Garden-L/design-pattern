#[path = "fixtures/02_factory_method.rs"]
mod after_factory;
#[path = "fixtures/01_direct.rs"]
mod before_factory;
use factory::NotificationFactory;
use factory_method as factory;

#[test]
fn factory_before_and_after_format_both_products() {
    for (before, after) in [
        (
            before_factory::email("Hello"),
            factory::EmailFactory.create("Hello").deliver(),
        ),
        (
            before_factory::sms("Hello"),
            factory::SmsFactory.create("Hello").deliver(),
        ),
    ] {
        assert_eq!(before, after);
    }
    assert_eq!(before_factory::email("Hello"), "EMAIL: Hello");
    assert_eq!(before_factory::sms("Hello"), "SMS: Hello");
    assert_eq!(after_factory::email("Hello"), "EMAIL: Hello");
    assert_eq!(after_factory::sms("Hello"), "SMS: Hello");
}

#[test]
fn factory_generic_and_trait_object_callers_use_identical_fixtures() {
    fn generic<F: NotificationFactory>(factory: &F, message: &str) -> String {
        factory.create(message).deliver()
    }
    fn dynamic(factory: &dyn NotificationFactory, message: &str) -> String {
        factory.create(message).deliver()
    }
    for (message, email, sms) in [
        ("", "EMAIL: ", "SMS: "),
        ("Hello", "EMAIL: Hello", "SMS: Hello"),
        ("안녕", "EMAIL: 안녕", "SMS: 안녕"),
    ] {
        assert_eq!(generic(&factory::EmailFactory, message), email);
        assert_eq!(dynamic(&factory::EmailFactory, message), email);
        assert_eq!(generic(&factory::SmsFactory, message), sms);
        assert_eq!(dynamic(&factory::SmsFactory, message), sms);
    }
}
