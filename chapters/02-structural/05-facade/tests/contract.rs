#[path = "fixtures/02_facade.rs"]
mod after_facade;
#[path = "fixtures/01_direct.rs"]
mod before_facade;

type FacadeExample = fn(&str, u32, bool) -> Result<u64, facade::OrderError>;

#[test]
fn facade_places_order_and_preserves_stage_errors() {
    let orders =
        facade::OrderFacade::new(facade::Catalog::new(20), facade::CardGateway::new(false));
    let request = facade::OrderRequest::new("book", 2);
    assert_eq!(
        orders.place_order(request.clone()),
        Ok(facade::OrderReceipt::new(40))
    );
    assert_eq!(
        orders.place_order(facade::OrderRequest::new("book", 0)),
        Err(facade::OrderError::InvalidQuantity)
    );
    assert_eq!(
        orders.place_order(facade::OrderRequest::new("missing", 1)),
        Err(facade::OrderError::Inventory(
            facade::InventoryError::UnknownSku
        ))
    );
    let declined =
        facade::OrderFacade::new(facade::Catalog::new(20), facade::CardGateway::new(true));
    assert_eq!(
        declined.place_order(request),
        Err(facade::OrderError::Payment(facade::PaymentError::Declined))
    );
    let examples: [FacadeExample; 2] = [before_facade::place_order, after_facade::place_order];
    for place_order in examples {
        assert_eq!(place_order("book", 2, false), Ok(40));
        assert_eq!(
            place_order("book", 0, false),
            Err(facade::OrderError::InvalidQuantity)
        );
        assert_eq!(
            place_order("missing", 1, false),
            Err(facade::OrderError::Inventory(
                facade::InventoryError::UnknownSku
            ))
        );
        assert_eq!(
            place_order("book", 2, true),
            Err(facade::OrderError::Payment(facade::PaymentError::Declined))
        );
    }
}
