#![cfg(feature = "response-types")]

use async_openai::types::responses::{
    EasyInputContent, ImageDetail, InputContent, InputItem, InputRole, Item, ItemResource,
    ItemResourceItem, MessageItem, MessageType, OutputItem, ResponseItemList, ResponseStreamEvent,
    ResponseTextParam, Role, TextResponseFormatConfiguration, WebSearchApproximateLocation,
    WebSearchApproximateLocationType, WebSearchCallStatus,
};
use serde_json::json;

#[test]
fn response_input_items_preserve_message_and_tool_payloads() {
    let page = json!({
        "object": "list",
        "first_id": "msg_1",
        "last_id": "fco_1",
        "has_more": false,
        "data": [
            {
                "id": "msg_1", "type": "message", "role": "user",
                "content": [{"type": "input_text", "text": "Look up the sample."}]
            },
            {
                "id": "msg_2", "type": "message", "role": "assistant", "status": "completed",
                "content": [{"type": "output_text", "text": "Checking.", "annotations": [], "logprobs": []}]
            },
            {
                "id": "fc_1", "type": "function_call", "status": "completed",
                "call_id": "call_1", "name": "lookup", "arguments": r#"{"sample":"A"}"#
            },
            {
                "id": "fco_1", "type": "function_call_output", "status": "completed",
                "call_id": "call_1", "output": "42"
            }
        ]
    });
    let items: ResponseItemList = serde_json::from_value(page.clone()).unwrap();

    assert!(matches!(
        items.data.as_slice(),
        [
            ItemResource::Item(ItemResourceItem::Message(_)),
            ItemResource::Item(ItemResourceItem::Message(_)),
            ItemResource::Item(ItemResourceItem::FunctionCall(_)),
            ItemResource::Item(ItemResourceItem::FunctionCallOutput(_))
        ]
    ));
    assert_eq!(serde_json::to_value(items).unwrap(), page);
}

#[test]
fn response_input_items_still_accept_references() {
    for value in [
        json!({"id": "item_1"}),
        json!({"id": "item_1", "type": null}),
        json!({"id": "item_1", "type": "item_reference"}),
        json!({"id": "item_1", "type": "unknown_item"}),
    ] {
        let item: ItemResource = serde_json::from_value(value.clone()).unwrap();
        let ItemResource::ItemReference(reference) = item else {
            panic!("expected a reference for {value}");
        };
        assert_eq!(reference.id, "item_1");
        assert_eq!(reference.r#type.as_deref(), value["type"].as_str());
    }
}

#[test]
fn input_item_easy_message_without_type_defaults_and_serializes_canonically() {
    let input_item: InputItem = serde_json::from_value(json!({
        "role": "user",
        "content": "hello from easy input"
    }))
    .expect("deserialize easy input without type");

    match &input_item {
        InputItem::EasyMessage(msg) => {
            assert_eq!(msg.r#type, MessageType::Message);
            assert_eq!(msg.role, Role::User);
            assert_eq!(
                msg.content,
                EasyInputContent::Text("hello from easy input".to_string())
            );
        }
        other => panic!("expected EasyMessage, got {other:?}"),
    }

    let serialized = serde_json::to_value(&input_item).expect("serialize input item");
    assert_eq!(
        serialized,
        json!({
            "type": "message",
            "role": "user",
            "content": "hello from easy input"
        })
    );
}

#[test]
fn web_search_approximate_location_without_type_defaults_and_serializes_canonically() {
    let location: WebSearchApproximateLocation = serde_json::from_value(json!({
        "country": "US"
    }))
    .expect("deserialize web search approximate location without type");

    assert_eq!(
        location.r#type,
        WebSearchApproximateLocationType::Approximate
    );
    assert_eq!(location.country.as_deref(), Some("US"));
    assert_eq!(location.city.as_deref(), None);
    assert_eq!(location.region.as_deref(), None);
    assert_eq!(location.timezone.as_deref(), None);

    let serialized = serde_json::to_value(&location).expect("serialize web search location");
    assert_eq!(
        serialized,
        json!({
            "type": "approximate",
            "country": "US"
        })
    );
}

#[test]
fn response_output_item_added_web_search_call_without_action_deserializes() {
    let event: ResponseStreamEvent = serde_json::from_value(json!({
        "type": "response.output_item.added",
        "sequence_number": 2,
        "output_index": 0,
        "item": {
            "id": "ws_123",
            "type": "web_search_call",
            "status": "in_progress"
        }
    }))
    .expect("deserialize in-progress web search call without action");

    match event {
        ResponseStreamEvent::ResponseOutputItemAdded(event) => match event.item {
            OutputItem::WebSearchCall(call) => {
                assert_eq!(call.id, "ws_123");
                assert_eq!(call.status, WebSearchCallStatus::InProgress);
                assert_eq!(call.action, None);
            }
            other => panic!("expected WebSearchCall, got {other:?}"),
        },
        other => panic!("expected ResponseOutputItemAdded, got {other:?}"),
    }
}

#[test]
fn input_item_easy_message_multimodal_without_detail_defaults_and_serializes_canonically() {
    let input_item: InputItem = serde_json::from_value(json!({
        "role": "user",
        "content": [
            {"type": "input_text", "text": "describe this"},
            {"type": "input_image", "image_url": "https://example.com/cat.png"}
        ]
    }))
    .expect("deserialize easy input image without detail");

    match &input_item {
        InputItem::EasyMessage(msg) => {
            assert_eq!(msg.r#type, MessageType::Message);
            assert_eq!(msg.role, Role::User);
            match &msg.content {
                EasyInputContent::ContentList(parts) => {
                    assert_eq!(parts.len(), 2);
                    match &parts[1] {
                        InputContent::InputImage(img) => {
                            assert_eq!(img.detail, ImageDetail::Auto);
                            assert_eq!(
                                img.image_url.as_deref(),
                                Some("https://example.com/cat.png")
                            );
                            assert_eq!(img.file_id, None);
                        }
                        other => panic!("expected InputImage, got {other:?}"),
                    }
                }
                other => panic!("expected ContentList, got {other:?}"),
            }
        }
        other => panic!("expected EasyMessage, got {other:?}"),
    }

    let serialized = serde_json::to_value(&input_item).expect("serialize input item");
    assert_eq!(
        serialized,
        json!({
            "type": "message",
            "role": "user",
            "content": [
                {"type": "input_text", "text": "describe this"},
                {"type": "input_image", "detail": "auto", "image_url": "https://example.com/cat.png"}
            ]
        })
    );
}

#[test]
fn response_text_param_without_format_defaults_to_text() {
    let param: ResponseTextParam =
        serde_json::from_value(json!({})).expect("deserialize ResponseTextParam without format");

    assert_eq!(param.format, TextResponseFormatConfiguration::Text);
    assert_eq!(param.verbosity, None);
}

#[test]
fn input_item_strict_message_multimodal_without_detail_defaults() {
    let input_item: InputItem = serde_json::from_value(json!({
        "type": "message",
        "role": "user",
        "content": [
            {"type": "input_image", "image_url": "https://example.com/cat.png"}
        ]
    }))
    .expect("deserialize strict input image without detail");

    match &input_item {
        InputItem::Item(Item::Message(MessageItem::Input(msg))) => {
            assert_eq!(msg.role, InputRole::User);
            match &msg.content[0] {
                InputContent::InputImage(img) => {
                    assert_eq!(img.detail, ImageDetail::Auto);
                }
                other => panic!("expected InputImage, got {other:?}"),
            }
        }
        other => panic!("expected Item::Message(Input), got {other:?}"),
    }
}

#[test]
fn shell_call_output_outcome_nesting() {
    // We want to validate that a shell_call_output correctly deserialises here.
    let input = json!([
      {
        "id": "sh_123",
        "type": "shell_call",
        "status": "completed",
        "action": {
          "commands": [
            "node --version"
          ],
          "max_output_length": null,
          "timeout_ms": null
        },
        "call_id": "call_456",
        "environment": {
          "type": "container_reference",
          "container_id": "cntr_789"
        }
      },
      {
        "id": "sho_abc",
        "type": "shell_call_output",
        "status": "completed",
        "call_id": "call_456",
        "max_output_length": null,
        "output": [
          {
            "outcome": {
              "type": "exit",
              "exit_code": 0
            },
            "stderr": "",
            "stdout": "v22.16.0\n"
          }
        ]
      },
      {
        "id": "msg_def",
        "type": "message",
        "status": "completed",
        "content": [
          {
            "type": "output_text",
            "annotations": [],
            "logprobs": [],
            "text": "```text\nv22.16.0\n```"
          }
        ],
        "phase": "final_answer",
        "role": "assistant"
      }
    ]);

    let items: Vec<OutputItem> =
        serde_json::from_value(input.clone()).expect("output items deserialise");

    let shell_call_output = items
        .iter()
        .find_map(|item| {
            if let OutputItem::ShellCallOutput(output) = item {
                Some(output)
            } else {
                None
            }
        })
        .expect("shell call output item");

    assert_eq!(&shell_call_output.id, "sho_abc");
    assert_eq!(shell_call_output.output.len(), 1);

    // We may as well test a round trip.
    let serialised = serde_json::to_value(&items).expect("output items serialise");
    assert_eq!(serialised, input);
}
