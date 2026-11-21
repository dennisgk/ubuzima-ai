//! Bounded local record retrieval. Source records remain unchanged.
use ubuzima_core::State;
pub fn build(state: &State, query: &str) -> serde_json::Value {
    let terms: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() > 2)
        .map(str::to_lowercase)
        .filter(|t| {
            ![
                "the", "and", "for", "can", "what", "how", "why", "with", "about", "this", "that",
                "please", "help", "having", "have", "pain", "hurts", "feel", "symptoms", "care",
                "steps", "next", "does", "now", "should",
            ]
            .contains(&t.as_str())
        })
        .collect();
    let questions = [
        "What first made you notice something was wrong?",
        "When did it start?",
        "What brings it on or makes it worse?",
        "What makes it better?",
        "What does it feel like?",
        "Where do you feel it?",
        "Does it spread elsewhere?",
        "Severity from 0 to 10",
        "How has it changed over time?",
        "Other symptoms",
        "Anything else",
    ];
    let mut records = vec![];
    for form in &state.forms {
        let answers:Vec<_>=form.answers.iter().enumerate().filter(|(_,a)|!a.trim().is_empty()).map(|(i,a)|serde_json::json!({"question":questions[i],"answer":a.chars().take(1600).collect::<String>()})).collect();
        records.push(serde_json::json!({"kind":"OPQRSTAA form","id":form.id,"updated":form.updated,"finalized":form.finalized,"answers":answers}));
    }
    for image in &state.images {
        let Some(output) = image.output.as_ref() else {
            continue;
        };
        let mut result = output["result"].clone();
        // Keep provenance and all class probabilities; omit raw logits, tensor dumps and image bytes.
        if let Some(object) = result.as_object_mut() {
            object.remove("native_scores");
        }
        records.push(serde_json::json!({"kind":"analyzed image","id":image.id,"date":image.timestamp,"model":image.model,"model_revision":output["model_revision"],"status":output["status"],"classification":result}));
    }
    let total = records.len();
    let query_lower = query.to_lowercase();
    let requested_form = query_lower.contains("form") || query_lower.contains("intake");
    let requested_image = query_lower.contains("image") || query_lower.contains("photo");
    let mut records: Vec<_> = records
        .into_iter()
        .filter_map(|record| {
            let is_form = record["kind"] == "OPQRSTAA form";
            let evidence = if is_form {
                record["answers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|answer| answer["answer"].as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                record["classification"].to_string()
            }
            .to_lowercase();
            let words: std::collections::HashSet<_> =
                evidence.split(|c: char| !c.is_alphanumeric()).collect();
            let matches = terms
                .iter()
                .filter(|term| words.contains(term.as_str()))
                .count();
            let named = record["id"]
                .as_str()
                .is_some_and(|id| !id.is_empty() && query_lower.contains(&id.to_lowercase()));
            let requested = (is_form && requested_form) || (!is_form && requested_image);
            (named || requested || matches > 0).then_some((named, matches, record))
        })
        .collect();
    records.sort_by_cached_key(|(named, matches, record)| {
        std::cmp::Reverse((
            *named,
            *matches,
            record["updated"]
                .as_str()
                .or_else(|| record["date"].as_str())
                .unwrap_or("")
                .to_string(),
        ))
    });
    let mut included = vec![];
    let mut size = 0;
    for (_, _, record) in records {
        let n = record.to_string().len();
        if size + n <= 24000 {
            size += n;
            included.push(record);
        }
    }
    let mentions_diabetic_foot = |text: &str| {
        let text = text.to_lowercase();
        (text.contains("diabet") || text.contains("diyabete"))
            && (text.contains("foot") || text.contains("ulcer"))
    };
    let care_references = if mentions_diabetic_foot(query)
        || (requested_form
            && included
                .first()
                .is_some_and(|record| mentions_diabetic_foot(&record["answers"].to_string())))
    {
        vec![
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../../assets/clinical-guidance.json"
            ))
            .expect("Bundled clinical reference JSON"),
        ]
    } else {
        vec![]
    };
    serde_json::json!({"care_references":care_references,"total_forms":state.forms.len(),"total_analyzed_images":state.images.iter().filter(|i|i.output.is_some()).count(),"omitted_records":total-included.len(),"records":included,"note":"Saved user answers and research classifier results. Missing answers are unknown. Classifier results are not diagnoses."})
}
