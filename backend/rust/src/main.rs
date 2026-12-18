use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use std::{env, time::Duration};

#[derive(Clone)]
struct App {
    client: Client,
    dashboard: Url,
}

#[derive(Deserialize)]
struct Dashboard {
    subjects: Vec<Subject>,
}

#[derive(Deserialize)]
struct Subject {
    id: String,
    name: String,
    topics: Vec<Topic>,
}

#[derive(Deserialize)]
struct Topic {
    title: String,
    accuracy: Option<u8>,
    weak: bool,
    notes: Vec<Note>,
    quizzes: Vec<Quiz>,
}

#[derive(Deserialize)]
struct Note {
    id: u64,
    title: String,
    completed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Quiz {
    id: u64,
    title: String,
    duration_seconds: u32,
}

#[derive(Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Reason {
    Revisit,
    Start,
    KeepPracticing,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Activity {
    Note {
        id: u64,
        title: String,
    },
    Quiz {
        id: u64,
        title: String,
        #[serde(rename = "durationSeconds")]
        duration_seconds: u32,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanItem {
    subject_id: String,
    subject: String,
    topic: String,
    reason: Reason,
    accuracy: Option<u8>,
    activity: Activity,
}

fn revision_plan(dashboard: Dashboard) -> Vec<PlanItem> {
    let mut candidates = Vec::new();
    for subject in dashboard.subjects {
        for topic in subject.topics {
            let reason = if topic.weak {
                Reason::Revisit
            } else if topic.accuracy.is_none() {
                Reason::Start
            } else {
                Reason::KeepPracticing
            };
            let activity = topic
                .notes
                .into_iter()
                .find(|note| !note.completed)
                .map(|note| Activity::Note {
                    id: note.id,
                    title: note.title,
                })
                .or_else(|| {
                    topic.quizzes.into_iter().next().map(|quiz| Activity::Quiz {
                        id: quiz.id,
                        title: quiz.title,
                        duration_seconds: quiz.duration_seconds,
                    })
                });
            if let Some(activity) = activity {
                candidates.push(PlanItem {
                    subject_id: subject.id.clone(),
                    subject: subject.name.clone(),
                    topic: topic.title,
                    reason,
                    accuracy: topic.accuracy,
                    activity,
                });
            }
        }
    }
    candidates.sort_by(|left, right| {
        (&left.reason, left.accuracy, &left.subject, &left.topic).cmp(&(
            &right.reason,
            right.accuracy,
            &right.subject,
            &right.topic,
        ))
    });
    candidates.truncate(3);
    candidates
}

async fn dashboard(State(app): State<App>, headers: HeaderMap) -> Response {
    let result = async {
        let cookie = headers
            .get(header::COOKIE)
            .ok_or(StatusCode::UNAUTHORIZED)?;
        let response = app
            .client
            .get(app.dashboard)
            .header(header::COOKIE, cookie)
            .send()
            .await
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        match response.status() {
            StatusCode::OK => {
                let mut data = response
                    .json::<serde_json::Value>()
                    .await
                    .map_err(|_| StatusCode::BAD_GATEWAY)?;
                let input = serde_json::from_value::<Dashboard>(data.clone())
                    .map_err(|_| StatusCode::BAD_GATEWAY)?;
                data["revisionPlan"] = serde_json::to_value(revision_plan(input))
                    .map_err(|_| StatusCode::BAD_GATEWAY)?;
                Ok(data)
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(StatusCode::UNAUTHORIZED),
            _ => Err(StatusCode::BAD_GATEWAY),
        }
    }
    .await;
    let mut response = match result {
        Ok(data) => Json(data).into_response(),
        Err(status) => {
            let message = if status == StatusCode::UNAUTHORIZED {
                "Sign in to continue."
            } else {
                "Your KCET progress could not be loaded."
            };
            #[derive(Serialize)]
            struct Error {
                error: &'static str,
            }
            (status, Json(Error { error: message })).into_response()
        }
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let origin = env::var("KCET_DJANGO_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".into());
    let app = App {
        dashboard: Url::parse(&origin)?.join("/api/dashboard/")?,
        client: Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()?,
    };
    let address = env::var("KCET_RUST_ADDRESS").unwrap_or_else(|_| "127.0.0.1:4312".into());
    let listener = tokio::net::TcpListener::bind(address).await?;
    axum::serve(
        listener,
        Router::new()
            .route("/healthz", get(|| async { "ok" }))
            .route("/api/dashboard/", get(dashboard))
            .with_state(app),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn topic(title: &str, accuracy: Option<u8>, weak: bool, completed: bool) -> Topic {
        Topic {
            title: title.into(),
            accuracy,
            weak,
            notes: vec![Note {
                id: 1,
                title: "Read".into(),
                completed,
            }],
            quizzes: vec![Quiz {
                id: 2,
                title: "Practice".into(),
                duration_seconds: 90,
            }],
        }
    }

    #[test]
    fn prioritises_weak_then_unpractised_topics_and_selects_available_work() {
        let result = revision_plan(Dashboard {
            subjects: vec![Subject {
                id: "physics".into(),
                name: "Physics".into(),
                topics: vec![
                    topic("Strong", Some(95), false, true),
                    topic("New", None, false, false),
                    topic("Weak", Some(40), true, true),
                    topic("Weakest", Some(22), true, true),
                ],
            }],
        });
        assert_eq!(
            result
                .iter()
                .map(|item| item.topic.as_str())
                .collect::<Vec<_>>(),
            ["Weakest", "Weak", "New"]
        );
        assert!(matches!(result[0].activity, Activity::Quiz { id: 2, .. }));
        assert!(matches!(result[2].activity, Activity::Note { id: 1, .. }));
    }

    #[test]
    fn dashboard_without_published_activities_has_no_actions() {
        let empty = Topic {
            title: "Unpublished".into(),
            accuracy: None,
            weak: false,
            notes: vec![],
            quizzes: vec![],
        };
        assert!(
            revision_plan(Dashboard {
                subjects: vec![Subject {
                    id: "chemistry".into(),
                    name: "Chemistry".into(),
                    topics: vec![empty],
                }]
            })
            .is_empty()
        );
    }
}
