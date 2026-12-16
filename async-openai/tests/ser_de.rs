use async_openai::types::chat::{
    ChatCompletionFunctions, ChatCompletionMessageToolCalls,
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    ChatCompletionStreamOptions, ChatCompletionTools, CreateChatCompletionRequest,
    CreateChatCompletionRequestArgs, FunctionCallStream,
};
use serde_json::json;

#[test]
fn chat_types_serde() {
    let request: CreateChatCompletionRequest = CreateChatCompletionRequestArgs::default()
        .messages([
            ChatCompletionRequestSystemMessageArgs::default()
                .content("your are a calculator")
                .build()
                .unwrap()
                .into(),
            ChatCompletionRequestUserMessageArgs::default()
                .content("what is the result of 1+1")
                .build()
                .unwrap()
                .into(),
        ])
        .build()
        .unwrap();
    // serialize the request
    let serialized = serde_json::to_string(&request).unwrap();
    // deserialize the request
    let deserialized: CreateChatCompletionRequest = serde_json::from_str(&serialized).unwrap();
    assert_eq!(request, deserialized);
}

#[test]
fn custom_tool_call_round_trips_with_custom_field() {
    let value = json!({
        "id": "call_1",
        "type": "custom",
        "custom": {
            "name": "run_sql",
            "input": "select 1"
        }
    });

    let tool_call: ChatCompletionMessageToolCalls =
        serde_json::from_value(value.clone()).expect("deserialize custom tool call");

    let ChatCompletionMessageToolCalls::Custom(custom_tool_call) = &tool_call else {
        panic!("expected custom tool call");
    };
    assert_eq!(custom_tool_call.custom.name, "run_sql");
    assert_eq!(custom_tool_call.custom.input, "select 1");
    assert_eq!(serde_json::to_value(tool_call).unwrap(), value);
}

#[test]
fn custom_tool_definition_preserves_optional_fields() {
    for custom in [
        json!({"name": "lookup"}),
        json!({"name": "lookup", "format": {"type": "text"}}),
        json!({
            "name": "lookup",
            "description": "Look up a value",
            "format": {
                "type": "grammar",
                "grammar": {"syntax": "regex", "definition": "[a-z]+"}
            }
        }),
    ] {
        let value = json!({"type": "custom", "custom": custom});
        let tool: ChatCompletionTools = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(tool).unwrap(), value);
    }
}

#[test]
fn legacy_function_definition_preserves_optional_parameters() {
    for value in [
        json!({"name": "lookup"}),
        json!({"name": "lookup", "parameters": {"type": "object"}}),
    ] {
        let function: ChatCompletionFunctions = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(function).unwrap(), value);
    }
}

#[test]
fn stream_options_none_fields_not_serialized() {
    // When include_obfuscation is None, it should not appear in the serialized JSON.
    // This is important for OpenAI-compatible providers (like NVIDIA NIM) that reject unknown fields.
    let stream_options = ChatCompletionStreamOptions {
        include_usage: Some(true),
        include_obfuscation: None,
    };

    let serialized = serde_json::to_string(&stream_options).unwrap();

    // Verify include_usage is present
    assert!(serialized.contains("include_usage"));
    // Verify include_obfuscation is NOT present (not even as null)
    assert!(
        !serialized.contains("include_obfuscation"),
        "include_obfuscation should not be serialized when None, but got: {}",
        serialized
    );

    // Test when both are None
    let stream_options_empty = ChatCompletionStreamOptions {
        include_usage: None,
        include_obfuscation: None,
    };

    let serialized_empty = serde_json::to_string(&stream_options_empty).unwrap();
    assert_eq!(serialized_empty, "{}");

    // Test roundtrip deserialization
    let deserialized: ChatCompletionStreamOptions = serde_json::from_str(&serialized).unwrap();
    assert_eq!(stream_options, deserialized);
}

#[test]
fn function_call_stream_none_fields_not_serialized() {
    // When name or arguments is None, it should not appear in the serialized JSON.
    // Streaming consumers that read function.arguments with a string default
    // (e.g. `dict.get('arguments', '')`) crash on explicit JSON null because the
    // key is present-but-null rather than absent.
    let fcs = FunctionCallStream {
        name: Some("get_weather".to_string()),
        arguments: None,
    };

    let serialized = serde_json::to_string(&fcs).unwrap();

    // Verify name is present
    assert!(serialized.contains("name"));
    // Verify arguments is NOT present (not even as null)
    assert!(
        !serialized.contains("arguments"),
        "arguments should not be serialized when None, but got: {}",
        serialized
    );

    // Test when both are None
    let fcs_empty = FunctionCallStream {
        name: None,
        arguments: None,
    };

    let serialized_empty = serde_json::to_string(&fcs_empty).unwrap();
    assert_eq!(serialized_empty, "{}");

    // Test roundtrip deserialization
    let deserialized: FunctionCallStream = serde_json::from_str(&serialized).unwrap();
    assert_eq!(fcs, deserialized);
}
