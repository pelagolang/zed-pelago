//! The Pelago extension for Zed: colours come from the Tree-sitter grammar (see `extension.toml`),
//! the language server is `pelago lsp` and the debugger is `pelago dap`, both from the compiler found on
//! the user's PATH.

use zed_extension_api::serde_json::{self, json, Value};
use zed_extension_api::{self as zed, Result};

/// The name of the debug adapter and of the debug locator in `extension.toml`.
const DEBUGGER: &str = "pelago";

struct PelagoExtension;

impl zed::Extension for PelagoExtension {
    fn new() -> Self {
        PelagoExtension
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let command = worktree.which("pelago").ok_or_else(|| {
            "the `pelago` tool is not on your PATH; install it, then restart the language server"
                .to_string()
        })?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".to_string()],
            env: worktree.shell_env(),
        })
    }

    fn get_dap_binary(
        &mut self,
        _adapter_name: String,
        config: zed::DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &zed::Worktree,
    ) -> Result<zed::DebugAdapterBinary> {
        let command = user_provided_debug_adapter_path
            .or_else(|| worktree.which("pelago"))
            .ok_or_else(|| {
                "the `pelago` tool is not on your PATH; install it, then start debugging again"
                    .to_string()
            })?;
        Ok(zed::DebugAdapterBinary {
            command: Some(command),
            arguments: vec!["dap".to_string()],
            envs: worktree.shell_env(),
            cwd: Some(worktree.root_path()),
            connection: None,
            request_args: zed::StartDebuggingRequestArguments {
                configuration: tidy_program(config.config),
                request: zed::StartDebuggingRequestArgumentsRequest::Launch,
            },
        })
    }

    fn dap_request_kind(
        &mut self,
        _adapter_name: String,
        config: Value,
    ) -> Result<zed::StartDebuggingRequestArgumentsRequest> {
        match config.get("request").and_then(Value::as_str) {
            Some("launch") => Ok(zed::StartDebuggingRequestArgumentsRequest::Launch),
            _ => Err("`pelago dap` only launches: set \"request\": \"launch\"".to_string()),
        }
    }

    /// The "new session" dialog: a program and its arguments.
    fn dap_config_to_scenario(&mut self, config: zed::DebugConfig) -> Result<zed::DebugScenario> {
        let zed::DebugRequest::Launch(launch) = config.request else {
            return Err("`pelago dap` cannot attach to a running program".to_string());
        };
        let request = json!({
            "request": "launch",
            "program": launch.program,
            "args": launch.args,
            "stopOnEntry": config.stop_on_entry.unwrap_or(false),
        });
        scenario(config.label, config.adapter, &request)
    }

    /// Turns the `pelago run` and `pelago test --filter` tasks of `tasks.json` into debug sessions.
    fn dap_locator_create_scenario(
        &mut self,
        _locator_name: String,
        build_task: zed::TaskTemplate,
        resolved_label: String,
        debug_adapter_name: String,
    ) -> Option<zed::DebugScenario> {
        if debug_adapter_name != DEBUGGER || build_task.command != "pelago" {
            return None;
        }
        let args: Vec<&str> = build_task.args.iter().map(String::as_str).collect();
        let request = match args.as_slice() {
            ["run", file] => json!({ "request": "launch", "program": file }),
            // A test lives in the package's `tests/` folder and is labelled `tests.file: name`.
            ["test", "--filter", name, folder] => json!({
                "request": "launch",
                "program": folder,
                "test": format!("tests.$ZED_STEM: {name}"),
            }),
            _ => return None,
        };
        scenario(resolved_label, debug_adapter_name, &request).ok()
    }
}

/// Removes the `..` parts of `program`: the test task names the package as `tests/..`, and `pelago dap`
/// compares paths as written when it places breakpoints.
fn tidy_program(config: String) -> String {
    let Ok(mut value) = serde_json::from_str::<Value>(&config) else {
        return config;
    };
    let Some(program) = value.get("program").and_then(Value::as_str) else {
        return config;
    };
    if !program.ends_with("/..") {
        return config;
    }
    // Both separators: on Windows the folder comes with `\`.
    let folder = program.trim_end_matches("/..");
    let Some(end) = folder.rfind(['/', '\\']) else {
        return config;
    };
    value["program"] = Value::from(&folder[..end]);
    value.to_string()
}

fn scenario(label: String, adapter: String, request: &Value) -> Result<zed::DebugScenario> {
    Ok(zed::DebugScenario {
        label,
        adapter,
        build: None,
        config: serde_json::to_string(request).map_err(|e| e.to_string())?,
        tcp_connection: None,
    })
}

zed::register_extension!(PelagoExtension);
