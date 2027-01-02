use serde_json::{Value, json};

use crate::offered::OfferedWin;

use super::join_win_timeline;

fn paper_lanterns_win() -> OfferedWin {
    OfferedWin {
        id: "paper_lanterns".to_owned(),
        family: "carnival".to_owned(),
        title: "Paper Lanterns over Still Water".to_owned(),
        frames: 19,
        duration_ms: 3600,
    }
}

fn paper_lanterns_timeline() -> Value {
    json!({
        "id": "paper_lanterns",
        "title": "Paper Lanterns over Still Water",
        "kind": "win",
        "tempo": 150,
        "time": { "numerator": 6, "denominator": 8 },
        "length_ms": 14400,
        "bar_count": 12,
        "sections": [
            {
                "name": "intro",
                "start_ms": 0,
                "end_ms": 3600,
                "bars": [
                    { "bar": 1, "section_bar": 1, "start_ms": 0, "end_ms": 1200, "beats": 6, "parts": ["brass"] },
                    { "bar": 2, "section_bar": 2, "start_ms": 1200, "end_ms": 2400, "beats": 6, "parts": ["brass"] },
                    { "bar": 3, "section_bar": 3, "start_ms": 2400, "end_ms": 3600, "beats": 6, "parts": ["brass"] }
                ]
            },
            {
                "name": "main_1",
                "start_ms": 3600,
                "end_ms": 4800,
                "bars": [
                    { "bar": 4, "section_bar": 1, "start_ms": 3600, "end_ms": 4800, "beats": 6, "parts": ["lead", "pluck", "pad", "bass", "fireworks"] }
                ]
            }
        ]
    })
}

#[test]
fn joins_win_frames_and_music_on_one_time_axis_and_answers_at_ms() {
    let win = paper_lanterns_win();
    let timeline = paper_lanterns_timeline();

    let joined = join_win_timeline(&win, &timeline, Some(2600)).unwrap();

    assert_eq!(joined["id"], "paper_lanterns");
    assert_eq!(joined["frame_count"], 19);
    assert_eq!(joined["animation_duration_ms"], 3600);
    assert_eq!(joined["music_length_ms"], 14400);
    assert_eq!(joined["frames"].as_array().unwrap().len(), 19);

    assert_eq!(joined["frames"][0]["frame"], 0);
    assert_eq!(joined["frames"][0]["start_ms"], 0);
    assert_eq!(joined["frames"][0]["end_ms"], 200);
    assert_eq!(joined["frames"][0]["section"], "intro");
    assert_eq!(joined["frames"][0]["bar"], 1);
    assert_eq!(joined["frames"][0]["beat"], 1);
    assert_eq!(joined["frames"][0]["parts"], json!(["brass"]));

    assert_eq!(joined["last_frame"]["frame"], 18);
    assert_eq!(joined["last_frame"]["start_ms"], 3600);
    assert_eq!(joined["last_frame"]["section"], "main_1");
    assert_eq!(joined["last_frame"]["bar"], 4);
    assert_eq!(joined["last_frame"]["beat"], 1);
    assert_eq!(
        joined["last_frame"]["parts"],
        json!(["lead", "pluck", "pad", "bass", "fireworks"])
    );

    assert_eq!(joined["at"]["ms"], 2600);
    assert_eq!(joined["at"]["frame"], 13);
    assert_eq!(joined["at"]["animation_done"], false);
    assert_eq!(joined["at"]["music_done"], false);
    assert_eq!(joined["at"]["section"], "intro");
    assert_eq!(joined["at"]["bar"], 3);
    assert_eq!(joined["at"]["section_bar"], 3);
    assert_eq!(joined["at"]["beat"], 2);
    assert_eq!(joined["at"]["parts"], json!(["brass"]));
}

#[test]
fn reports_music_done_at_and_after_length_ms() {
    let win = paper_lanterns_win();
    let timeline = paper_lanterns_timeline();

    let at_end = join_win_timeline(&win, &timeline, Some(14400)).unwrap();

    assert_eq!(at_end["at"]["frame"], 18);
    assert_eq!(at_end["at"]["animation_done"], true);
    assert_eq!(at_end["at"]["music_done"], true);
    assert_eq!(at_end["at"]["section"], Value::Null);
    assert_eq!(at_end["at"]["bar"], Value::Null);
    assert_eq!(at_end["at"]["beat"], Value::Null);
    assert_eq!(at_end["at"]["parts"], json!([]));
}

#[test]
fn joins_three_four_and_omits_at_when_not_requested() {
    let win = OfferedWin {
        id: "trumpets_1".to_owned(),
        family: "trumpets".to_owned(),
        title: "Kings in Order".to_owned(),
        frames: 5,
        duration_ms: 800,
    };
    let timeline = json!({
        "id": "trumpets_1",
        "title": "Kings in Order",
        "kind": "win",
        "tempo": 92,
        "time": { "numerator": 3, "denominator": 4 },
        "length_ms": 1957,
        "bar_count": 1,
        "sections": [
            {
                "name": "intro",
                "start_ms": 0,
                "end_ms": 1957,
                "bars": [
                    { "bar": 1, "section_bar": 1, "start_ms": 0, "end_ms": 1957, "beats": 3, "parts": ["brass"] }
                ]
            }
        ]
    });

    let joined = join_win_timeline(&win, &timeline, None).unwrap();

    assert!(joined.get("at").is_none());
    assert_eq!(joined["frames"][3]["frame"], 3);
    assert_eq!(joined["frames"][3]["start_ms"], 600);
    assert_eq!(joined["frames"][3]["beat"], 1);
    assert_eq!(joined["frames"][4]["frame"], 4);
    assert_eq!(joined["frames"][4]["start_ms"], 800);
    assert_eq!(joined["frames"][4]["beat"], 2);
}

#[test]
fn rejects_incomplete_timeline_json() {
    let win = paper_lanterns_win();
    let missing = json!({ "id": "paper_lanterns" });

    let err = join_win_timeline(&win, &missing, None).unwrap_err();
    assert!(err.contains("length_ms"), "{err}");
}
