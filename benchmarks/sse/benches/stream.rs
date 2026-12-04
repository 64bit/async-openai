use std::{hint::black_box, sync::Arc};

use async_openai::{
    error::{OpenAIError, StreamError},
    types::{
        chat::CreateChatCompletionStreamResponse, responses::ResponseStreamEvent,
        stream::StreamResponse,
    },
};
use bytes::Bytes;
use eventsource_stream::Event;
use futures::{stream, Stream, StreamExt, TryStreamExt};
use russe::reqwest_0_13::ReqwestExt;
use serde::de::DeserializeOwned;

fn main() {
    divan::main();
}

#[divan::bench(args = [32, 0, 8192], consts = [false, true])]
fn chat<const RUSSE: bool>(b: divan::Bencher, chunk: usize) {
    measure::<CreateChatCompletionStreamResponse, RUSSE>(b, chunk, "data: {\"id\":\"chatcmpl-123\",\"object\":\"chat.completion.chunk\",\"created\":1700000000,\"model\":\"gpt-4o\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\" hello\"},\"finish_reason\":null}]}\n\n");
}

#[divan::bench(args = [32, 0, 8192], consts = [false, true])]
fn responses<const RUSSE: bool>(b: divan::Bencher, chunk: usize) {
    measure::<ResponseStreamEvent, RUSSE>(b, chunk, "event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"sequence_number\":5,\"item_id\":\"msg_123\",\"output_index\":0,\"content_index\":0,\"delta\":\" hello\"}\n\n");
}

fn measure<T: DeserializeOwned + Send + 'static, const RUSSE: bool>(
    b: divan::Bencher,
    chunk: usize,
    frame: &str,
) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();

    // A width of zero supplies one complete data event per body chunk.
    let width = if chunk == 0 { frame.len() } else { chunk };
    let wire = Bytes::from(
        frame.repeat(512) + "event: keepalive\ndata: ignored\n\ndata: [DONE]\n\ndata: invalid\n\n",
    );
    let parts: Arc<[Bytes]> = (0..wire.len())
        .step_by(width)
        .map(|i| wire.slice(i..wire.len().min(i + width)))
        .collect();

    b.bench_local(|| {
        rt.block_on(async {
            let parts = parts.clone();
            let body = reqwest::Body::wrap_stream(stream::iter(
                (0..parts.len()).map(move |i| Ok::<_, std::io::Error>(parts[i].clone())),
            ));
            let response = http::Response::new(body).into();
            let mut output = if RUSSE {
                candidate::<T>(response)
            } else {
                baseline::<T>(response)
            };

            let mut count = 0;
            while let Some(value) = output.next().await {
                black_box(value.unwrap());
                count += 1;
            }

            assert_eq!(count, 512);
        })
    });
}

fn baseline<T: DeserializeOwned + Send + 'static>(
    response: reqwest::Response,
) -> StreamResponse<T> {
    let bytes = response.bytes_stream().map_err(std::io::Error::other);
    deliver(eventsource_stream::EventStream::new(bytes))
}

fn candidate<T: DeserializeOwned + Send + 'static>(
    response: reqwest::Response,
) -> StreamResponse<T> {
    let mut last_id = String::new();
    let events = response.sse_stream().filter_map(move |result| {
        let event = match result {
            Ok(russe::Event::Message(message)) => {
                if let Some(id) = message.id {
                    last_id = id.to_string();
                }

                Some(Ok(Event {
                    event: message
                        .event
                        .as_deref()
                        .filter(|s| !s.is_empty())
                        .unwrap_or("message")
                        .to_owned(),
                    data: message.data.to_string(),
                    id: last_id.clone(),
                    retry: message.retry,
                }))
            }
            Ok(_) => None,
            Err(err) => Some(Err(err)),
        };

        futures::future::ready(event)
    });
    deliver(events)
}

// Mirror the native client's cancellation, event filtering, JSON mapping, and delivery.
fn deliver<T, E>(events: impl Stream<Item = Result<Event, E>> + Send + 'static) -> StreamResponse<T>
where
    T: DeserializeOwned + Send + 'static,
    E: std::fmt::Display + Send,
{
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut events = std::pin::pin!(events);

        while let Some(result) = tokio::select! {
            biased;
            _ = tx.closed() => None,
            result = events.next() => result,
        } {
            let event = match result {
                Ok(event) => event,
                Err(err) => {
                    let _ = tx.send(Err(OpenAIError::StreamError(Box::new(
                        StreamError::EventStream(err.to_string()),
                    ))));
                    break;
                }
            };

            if event.data == "[DONE]" {
                break;
            }
            if event.event == "keepalive" {
                continue;
            }

            let value = serde_json::from_str(&event.data)
                .map_err(|err| OpenAIError::JSONDeserialize(err, event.data.clone()));
            if tx.send(value).is_err() {
                break;
            }
        }
    });

    Box::pin(tokio_stream::wrappers::UnboundedReceiverStream::new(rx))
}
