pub struct IntegrationTestOnly;

#[test]
fn integration_test_only() {
    assert_eq!(
        semantic_consumer::direct_edges(&semantic_provider::Record::new(2)),
        4
    );
}
