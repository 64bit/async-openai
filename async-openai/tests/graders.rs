use async_openai::types::evals::{EvalGraderTextSimilarity, TextSimilarityMetric};
use async_openai::types::graders::GraderTextSimilarityEvaluationMetric;
use serde_json::json;

// The values of `evaluation_metric` in the `GraderTextSimilarity` schema of the OpenAPI spec.
const EVALUATION_METRICS: [&str; 11] = [
    "cosine",
    "fuzzy_match",
    "bleu",
    "gleu",
    "meteor",
    "rouge_1",
    "rouge_2",
    "rouge_3",
    "rouge_4",
    "rouge_5",
    "rouge_l",
];

#[test]
fn text_similarity_metrics_use_the_names_from_the_spec() {
    for name in EVALUATION_METRICS {
        let metric: GraderTextSimilarityEvaluationMetric =
            serde_json::from_value(json!(name)).unwrap();
        assert_eq!(serde_json::to_value(metric).unwrap(), json!(name));

        let metric: TextSimilarityMetric = serde_json::from_value(json!(name)).unwrap();
        assert_eq!(serde_json::to_value(metric).unwrap(), json!(name));
    }
}

#[test]
fn rouge_text_similarity_grader_round_trips() {
    let value = json!({
        "name": "summary overlap",
        "input": "{{ sample.output_text }}",
        "reference": "{{ item.summary }}",
        "evaluation_metric": "rouge_2",
        "pass_threshold": 0.5
    });

    let grader: EvalGraderTextSimilarity = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(
        grader.grader.evaluation_metric,
        GraderTextSimilarityEvaluationMetric::Rouge2
    );
    assert_eq!(serde_json::to_value(grader).unwrap(), value);
}
