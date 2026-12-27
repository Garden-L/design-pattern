#[path = "fixtures/02_newtype.rs"]
mod after_newtype;
#[path = "fixtures/01_direct.rs"]
mod before_newtype;

#[test]
fn newtype_requires_explicit_identity_conversion() {
    let user = newtype::UserId::new(7);
    let order = newtype::OrderId::new(7);
    assert_eq!(user.get(), 7);
    assert_eq!(order.get(), 7);
    assert_eq!(newtype::UserId::from_raw(8).into_raw(), 8);
    assert_eq!(before_newtype::describe(7, 8), "user 7 ordered 8");
    assert_eq!(
        after_newtype::describe(user, newtype::OrderId::new(8)),
        "user 7 ordered 8"
    );
}
