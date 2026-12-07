use serde::Deserialize;

#[derive(Deserialize, Default)]
struct Input {
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    model: Option<Model>,
    #[serde(default)]
    workspace: Option<Workspace>,
    #[serde(default)]
    cost: Option<Cost>,
    #[serde(default)]
    context_window: Option<Context>,
    #[serde(default)]
    effort: Option<Effort>,
}

#[derive(Deserialize, Default)]
struct Model {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    display_name: Option<String>,
}

#[derive(Deserialize, Default)]
struct Workspace {
    #[serde(default)]
    current_dir: Option<String>,
}

#[derive(Deserialize, Default)]
struct Cost {
    #[serde(default)]
    total_cost_usd: Option<f64>,
}

#[derive(Deserialize, Default)]
struct Context {
    #[serde(default)]
    context_window_size: Option<f64>,
    #[serde(default)]
    used_percentage: Option<f64>,
    #[serde(default)]
    used_tokens: Option<f64>,
}

#[derive(Deserialize, Default)]
struct Effort {
    #[serde(default)]
    level: Option<String>,
}

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
    println!("{}", render(&input));
}

const MODEL_ICON: &str = "🧠";
const EFFORT_ICON: &str = "💪";
const CONTEXT_ICON: &str = "💭";
const COST_ICON: &str = "💰";
const WORKING_DIR_ICON: &str = "📂";

fn render(json: &str) -> String {
    let input: Input = serde_json::from_str(json).unwrap_or_default();

    let model = parse_model(&input);
    let model_out = format!("{MODEL_ICON} {model}");

    let effort = parse_effort(&input);
    let effort_out = format!("{EFFORT_ICON} {effort}");

    let context = parse_context(&input);
    let context_out = format!("{CONTEXT_ICON} {context}%");

    let cost = parse_cost(&input);
    let cost_out = format!("{COST_ICON} ${cost:.2}");

    let working_dir = parse_working_dir(&input);
    let working_dir_out = format!("{WORKING_DIR_ICON} {working_dir}");

    format!("{model_out} {effort_out} {context_out} {cost_out} {working_dir_out}")
}

fn parse_model(input: &Input) -> &str {
    input
        .model
        .as_ref()
        .and_then(|model| {
            model
                .display_name
                .as_deref()
                .filter(|s| !s.is_empty())
                .or_else(|| model.id.as_deref().filter(|s| !s.is_empty()))
        })
        .unwrap_or("?")
}

fn parse_effort(input: &Input) -> &str {
    input
        .effort
        .as_ref()
        .and_then(|e| e.level.as_deref())
        .filter(|level| !level.is_empty())
        .unwrap_or("?")
}

fn parse_context(input: &Input) -> i32 {
    input
        .context_window
        .as_ref()
        .and_then(|cw| {
            cw.used_percentage.or_else(|| {
                let (used, size) = (cw.used_tokens?, cw.context_window_size?);
                (size > 0.0).then_some(used / size * 100.0)
            })
        })
        .unwrap_or(0.0)
        .round() as i32
}

fn parse_cost(input: &Input) -> f64 {
    input
        .cost
        .as_ref()
        .and_then(|cost| cost.total_cost_usd)
        .unwrap_or(0.0)
}

fn parse_working_dir(input: &Input) -> &str {
    input
        .workspace
        .as_ref()
        .and_then(|w| w.current_dir.as_deref())
        .or(input.cwd.as_deref())
        .filter(|dir| !dir.is_empty())
        .map(|dir| {
            std::path::Path::new(dir)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(dir)
        })
        .unwrap_or("?")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_input_renders_expected_line() {
        let json = r#"{
            "model": {"display_name": "Opus"},
            "effort": {"level": "high"},
            "context_window": {"used_percentage": 42.4},
            "cost": {"total_cost_usd": 1.234}
        }"#;
        assert_eq!(
            render(json),
            format!(
                "{MODEL_ICON} Opus {EFFORT_ICON} high {CONTEXT_ICON} 42% {COST_ICON} $1.23 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn model_defaults_to_id_when_display_name_empty_or_missing() {
        assert_eq!(
            render(r#"{"model": {"display_name": "", "id": "claude-opus"}}"#),
            format!(
                "{MODEL_ICON} claude-opus {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
        assert_eq!(
            render(r#"{"model": {"id": "claude-opus"}}"#),
            format!(
                "{MODEL_ICON} claude-opus {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn model_defaults_to_question_mark_when_empty() {
        assert_eq!(
            render(r#"{"model": {"display_name": ""}}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
        assert_eq!(
            render(r#"{"model": {"id": ""}}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn model_defaults_to_question_mark_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn effort_defaults_to_question_mark_when_empty() {
        assert_eq!(
            render(r#"{"effort": ""}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
        assert_eq!(
            render(r#"{"effort": {"level": ""}}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn effort_defaults_to_question_mark_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn context_used_percentage_takes_priority_over_used_tokens() {
        let json = r#"{"context_window": {"used_percentage": 10.0, "used_tokens": 900,
            "context_window_size": 1000}}"#;
        assert_eq!(
            render(json),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 10% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn context_computed_from_tokens_and_size() {
        let json = r#"{"context_window": {"used_tokens": 250, "context_window_size": 1000}}"#;
        assert_eq!(
            render(json),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 25% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn context_defaults_to_zero_when_size_is_zero() {
        let json = r#"{"context_window": {"used_tokens": 250, "context_window_size": 0}}"#;
        assert_eq!(
            render(json),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn context_rounds_to_nearest_integer() {
        let json = r#"{"context_window": {"used_percentage": 42.5}}"#;
        assert_eq!(
            render(json),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 43% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn cost_is_formatted_with_two_decimals() {
        assert_eq!(
            render(r#"{"cost": {"total_cost_usd": 1.5}}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $1.50 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn cost_defaults_to_zero_when_empty() {
        assert_eq!(
            render(r#"{"cost": {"total_cost_usd": }}"#),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn cost_defaults_to_zero_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn invalid_json_renders_default_line() {
        assert_eq!(
            render("not json"),
            format!(
                "{MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% {COST_ICON} $0.00 \
                 {WORKING_DIR_ICON} ?"
            )
        );
    }

    #[test]
    fn directory_uses_basename_of_current_dir() {
        let json = r#"{"workspace": {"current_dir": "/nonexistent/some/worktree"}}"#;
        assert!(render(json).ends_with(&format!("{WORKING_DIR_ICON} worktree")));
    }

    #[test]
    fn directory_falls_back_to_cwd() {
        let json = r#"{"cwd": "/nonexistent/other"}"#;
        assert!(render(json).ends_with(&format!("{WORKING_DIR_ICON} other")));
    }
}
