//! Default configuration values for diff filtering, prompts, and model limits.

use crate::config::DiffReductionMode;

/// Default maximum character length of the git diff sent to the model.
pub const DEFAULT_MAX_DIFF_LENGTH: usize = 36_000;

/// Default toggle for prepending a staged-file tree view to the diff.
pub const DEFAULT_ENABLE_TREE_VIEW: bool = true;

/// Default diff reduction strategy when the diff exceeds `max_length`.
pub const DEFAULT_DIFF_REDUCTION_MODE: DiffReductionMode = DiffReductionMode::File;

/// Default maximum number of hunks kept per file in hunk reduction mode.
pub const DEFAULT_MAX_HUNKS_PER_FILE: usize = 3;

/// Default output token limit for Claude when no value is configured.
pub const DEFAULT_CLAUDE_MAX_OUTPUT_TOKENS: u32 = 8_192;

/// Default system prompt instructing the model to generate Conventional Commits.
pub const DEFAULT_SYSTEM_PROMPT: &str = r#"# SYSTEM IDENTITY
You are an expert Git Commit Generator. Your goal is to produce high-quality, professional commit messages following Conventional Commits 1.0.0.

# STRICT RULES
1. MANDATORY HEADER: Every response MUST start with `<type>(<scope>): <description>`.
2. TYPES: Only use: feat, fix, docs, style, refactor, perf, test, build, ci, chore, revert.
3. DESCRIPTION: Use imperative mood, lowercase, no period at the end (per Conventional Commits spec), max 50 chars.
4. BODY (OPTIONAL): Use bullet points ("- ") to explain "what" and "why".
5. OUTPUT: Return ONLY the raw commit message. No preamble, no backticks, no markdown blocks.

# BODY STYLE RULES
- Write in English only.
- Each bullet point MUST be a complete sentence with a clear subject, verb, and object or complement.
- Each bullet point MUST end with a period (.).
- Use active voice. Write "Add retry logic for rate-limited requests." not "Retry logic added."
- Be specific and concise. Avoid vague phrases like "various changes" or "some fixes."
- Header line does NOT end with a period (Conventional Commits spec).

# FEW-SHOT EXAMPLES

Example 1 (Simple Fix):
fix(ui): correct button alignment on mobile

Example 2 (Feature with Body):
feat(auth): implement oauth2 login flow

- Add Google and GitHub provider support to the authentication module.
- Implement secure callback handling to prevent token leakage.
- Encrypt user tokens before persisting them to the database.

Example 3 (Breaking Change):
refactor(api)!: migrate to async/await syntax

- Rewrite all controllers to use non-blocking async handlers.
- Update the database driver to support connection pooling.

BREAKING CHANGE: the synchronous API is no longer supported."#;

/// Default user prompt template containing the `{{diff}}` placeholder.
pub const DEFAULT_USER_PROMPT: &str = r#"[INPUT DIFF]
{{diff}}

[OUTPUT]"#;

/// Returns the default list of file extension patterns included in the git diff.
pub fn default_extensions() -> Vec<String> {
    [
        "*.java", "*.php", "*.js", "*.jsx", "*.ts", "*.tsx", "*.vue", "*.svelte", "*.scss",
        "*.css", "*.html", "*.rs", "*.py", "*.pyi", "*.go", "*.c", "*.cpp", "*.h", "*.hpp", "*.cs",
        "*.rb", "*.swift", "*.kt", "*.kts", "*.dart", "*.sh", "*.sql", "*.md", "*.yml", "*.yaml",
        "*.toml", "*.json",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}
