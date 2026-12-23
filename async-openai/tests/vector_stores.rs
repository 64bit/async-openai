use async_openai::types::vectorstores::{
    AttributeValue, VectorStoreFileAttributes, VectorStoreSearchResultsPage,
};
use serde_json::{json, Value};

fn search_results(attributes: Value) -> Value {
    json!({
        "object": "vector_store.search_results.page",
        "search_query": ["quarterly revenue"],
        "data": [{
            "file_id": "file-abc123",
            "filename": "report.pdf",
            "score": 0.5,
            "attributes": attributes,
            "content": [{"type": "text", "text": "Revenue grew."}]
        }],
        "has_more": false,
        "next_page": null
    })
}

#[test]
fn file_attributes_can_be_strings_numbers_and_booleans() {
    let value = json!({
        "author": "Jane Smith",
        "year": 2025,
        "rating": 4.5,
        "reviewed": true
    });

    let attributes: VectorStoreFileAttributes = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(attributes.0["author"], AttributeValue::from("Jane Smith"));
    assert_eq!(attributes.0["year"], AttributeValue::from(2025));
    assert_eq!(attributes.0["rating"], AttributeValue::from(4.5));
    assert_eq!(attributes.0["reviewed"], AttributeValue::from(true));
    assert_eq!(serde_json::to_value(attributes).unwrap(), value);
}

#[test]
fn search_result_with_a_decimal_attribute_round_trips() {
    let value = search_results(json!({"rating": 4.5}));

    let page: VectorStoreSearchResultsPage = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(serde_json::to_value(page).unwrap(), value);
}

#[test]
fn search_result_without_attributes_round_trips() {
    let value = search_results(Value::Null);

    let page: VectorStoreSearchResultsPage = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(page.data[0].attributes, None);
    assert_eq!(serde_json::to_value(page).unwrap(), value);
}
