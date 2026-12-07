use serde::Deserialize;

const WORKING_DIR_ICON: &str = "📂";
const GIT_BRANCH_ICON: &str = "🌿";
const MODEL_ICON: &str = "🧠";
const EFFORT_ICON: &str = "💪";
const CONTEXT_ICON: &str = "💭";
const COST_ICON: &str = "💰";
const SEPARATOR: &str = " ";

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

fn render(json: &str) -> String {
    let input: Input = serde_json::from_str(json).unwrap_or_default();

    let working_dir = get_working_dir(&input);
    let git_branch = get_git_branch(&input);
    let model = get_model(&input);
    let effort = get_effort(&input);
    let context = get_context(&input);
    let cost = get_cost(&input);

    let mut segments = vec![working_dir, git_branch, model, effort, context, cost];
    segments.retain(|segment| !segment.is_empty());
    segments.join(SEPARATOR)
}

fn get_working_dir(input: &Input) -> String {
    let working_dir = parse_working_dir(input);
    format_working_dir(working_dir)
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

fn format_working_dir(working_dir: &str) -> String {
    format!("{WORKING_DIR_ICON} {working_dir}")
}

fn get_git_branch(input: &Input) -> String {
    let git_branch = parse_git_branch(input);
    format_git_branch(git_branch)
}

fn parse_git_branch(input: &Input) -> Option<String> {
    let dir = input
        .workspace
        .as_ref()
        .and_then(|w| w.current_dir.as_deref())
        .or(input.cwd.as_deref())
        .filter(|dir| !dir.is_empty())?;
    let output = std::process::Command::new("git")
        .args(["-C", dir, "branch", "--show-current"])
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let git_branch = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (!git_branch.is_empty()).then_some(git_branch)
}

fn format_git_branch(git_branch: Option<String>) -> String {
    git_branch.map_or(String::new(), |git_branch| {
        format!("{GIT_BRANCH_ICON} {git_branch}")
    })
}

fn get_model(input: &Input) -> String {
    let model = parse_model(input);
    format_model(model)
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

fn format_model(model: &str) -> String {
    format!("{MODEL_ICON} {model}")
}

fn get_effort(input: &Input) -> String {
    let effort = parse_effort(input);
    format_effort(effort)
}

fn parse_effort(input: &Input) -> &str {
    input
        .effort
        .as_ref()
        .and_then(|e| e.level.as_deref())
        .filter(|level| !level.is_empty())
        .unwrap_or("?")
}

fn format_effort(effort: &str) -> String {
    format!("{EFFORT_ICON} {effort}")
}

fn get_context(input: &Input) -> String {
    let context = parse_context(input);
    format_context(context)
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

fn format_context(context: i32) -> String {
    format!("{CONTEXT_ICON} {context}%")
}

fn get_cost(input: &Input) -> String {
    let cost = parse_cost(input);
    format_cost(cost)
}

fn parse_cost(input: &Input) -> f64 {
    input
        .cost
        .as_ref()
        .and_then(|cost| cost.total_cost_usd)
        .unwrap_or(0.0)
}

fn format_cost(cost: f64) -> String {
    format!("{COST_ICON} ${cost:.2}")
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
                "{WORKING_DIR_ICON} ? {MODEL_ICON} Opus {EFFORT_ICON} high {CONTEXT_ICON} 42% \
                {COST_ICON} $1.23"
            )
        );
    }

    #[test]
    fn model_defaults_to_id_when_display_name_empty_or_missing() {
        assert_eq!(
            render(r#"{"model": {"display_name": "", "id": "claude-opus"}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} claude-opus {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
        assert_eq!(
            render(r#"{"model": {"id": "claude-opus"}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} claude-opus {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn model_defaults_to_question_mark_when_empty() {
        assert_eq!(
            render(r#"{"model": {"display_name": ""}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
        assert_eq!(
            render(r#"{"model": {"id": ""}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn model_defaults_to_question_mark_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn effort_defaults_to_question_mark_when_empty() {
        assert_eq!(
            render(r#"{"effort": ""}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
        assert_eq!(
            render(r#"{"effort": {"level": ""}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn effort_defaults_to_question_mark_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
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
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 10% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn context_computed_from_tokens_and_size() {
        let json = r#"{"context_window": {"used_tokens": 250, "context_window_size": 1000}}"#;
        assert_eq!(
            render(json),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 25% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn context_defaults_to_zero_when_size_is_zero() {
        let json = r#"{"context_window": {"used_tokens": 250, "context_window_size": 0}}"#;
        assert_eq!(
            render(json),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn context_rounds_to_nearest_integer() {
        let json = r#"{"context_window": {"used_percentage": 42.5}}"#;
        assert_eq!(
            render(json),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 43% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn cost_is_formatted_with_two_decimals() {
        assert_eq!(
            render(r#"{"cost": {"total_cost_usd": 1.5}}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $1.50"
            )
        );
    }

    #[test]
    fn cost_defaults_to_zero_when_empty() {
        assert_eq!(
            render(r#"{"cost": {"total_cost_usd": }}"#),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn cost_defaults_to_zero_when_missing() {
        assert_eq!(
            render("{}"),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn invalid_json_renders_default_line() {
        assert_eq!(
            render("not json"),
            format!(
                "{WORKING_DIR_ICON} ? {MODEL_ICON} ? {EFFORT_ICON} ? {CONTEXT_ICON} 0% \
                {COST_ICON} $0.00"
            )
        );
    }

    #[test]
    fn directory_uses_basename_of_current_dir() {
        let json = r#"{"workspace": {"current_dir": "/nonexistent/some/worktree"}}"#;
        assert!(render(json).starts_with(&format!("{WORKING_DIR_ICON} worktree")));
    }

    #[test]
    fn directory_falls_back_to_cwd() {
        let json = r#"{"cwd": "/nonexistent/other"}"#;
        assert!(render(json).starts_with(&format!("{WORKING_DIR_ICON} other")));
    }

    #[test]
    fn git_branch_is_read_from_git_repository() {
        let dir = std::env::temp_dir().join(format!("status-line-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let status = std::process::Command::new("git")
            .args(["init", "-q", "-b", "my-branch"])
            .arg(&dir)
            .status()
            .unwrap();
        assert!(status.success());

        let json = format!(r#"{{"cwd": {:?}}}"#, dir.to_str().unwrap());
        let line = render(&json);
        std::fs::remove_dir_all(&dir).unwrap();

        assert!(
            line.contains(&format!("{GIT_BRANCH_ICON} my-branch")),
            "{line}"
        );
    }
}
