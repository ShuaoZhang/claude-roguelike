use serde_json::{json, Value};
use std::path::PathBuf;

pub fn settings_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".claude")
        .join("settings.json")
}

pub fn read_settings() -> Result<Value, Box<dyn std::error::Error>> {
    let path = settings_path();
    if path.exists() {
        let data = std::fs::read_to_string(&path)?;
        let val: Value = serde_json::from_str(&data)?;
        Ok(val)
    } else {
        Ok(json!({}))
    }
}

pub fn write_settings(settings: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(&path, json)?;
    Ok(())
}

fn hook_entry(command: &str, async_rewake: bool, timeout: Option<u64>) -> Value {
    let mut hook = json!({
        "type": "command",
        "command": command,
    });
    if async_rewake {
        hook["asyncRewake"] = json!(true);
        hook["rewakeMessage"] = json!("Game card selection ready — ask the user to pick (see card list below) then run the card-pick command.");
        hook["rewakeSummary"] = json!("🎴 Roguelike card");
    }
    if let Some(t) = timeout {
        hook["timeout"] = json!(t);
    }
    json!({
        "matcher": "",
        "hooks": [hook]
    })
}

pub fn add_hooks(settings: &mut Value) -> Result<(), Box<dyn std::error::Error>> {
    // Resolve the absolute path to the running binary so the hook works regardless of $PATH.
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "claude-roguelike".to_string());

    let hooks = settings
        .as_object_mut()
        .ok_or("settings is not an object")?
        .entry("hooks")
        .or_insert_with(|| json!({}));

    let hooks_obj = hooks.as_object_mut().ok_or("hooks is not an object")?;

    // PostToolUse: async-rewake, waits up to 12s for cards to appear after the tool event
    // so Claude is woken with the card list as soon as the game offers cards.
    let post_tool_cmd = format!("{} event tool --wait=12", exe);
    let notify_cmd = format!("{} event notify", exe);

    for (event, command, async_rewake, timeout) in [
        ("PostToolUse", post_tool_cmd.as_str(), true, Some(20u64)),
        ("Notification", notify_cmd.as_str(), false, None),
    ] {
        let arr = hooks_obj
            .entry(event)
            .or_insert_with(|| json!([]));
        let arr = arr.as_array_mut().ok_or("hook event is not an array")?;

        arr.retain(|entry| !entry_is_ours(entry));

        arr.push(hook_entry(command, async_rewake, timeout));
    }

    Ok(())
}

pub fn remove_hooks(settings: &mut Value) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(hooks) = settings.get_mut("hooks").and_then(|h| h.as_object_mut()) {
        for (_event, arr) in hooks.iter_mut() {
            if let Some(arr) = arr.as_array_mut() {
                arr.retain(|entry| !entry_is_ours(entry));
            }
        }

        let empty_keys: Vec<String> = hooks
            .iter()
            .filter(|(_, v)| v.as_array().map_or(false, |a| a.is_empty()))
            .map(|(k, _)| k.clone())
            .collect();
        for key in empty_keys {
            hooks.remove(&key);
        }

        if hooks.is_empty() {
            if let Some(obj) = settings.as_object_mut() {
                obj.remove("hooks");
            }
        }
    }
    Ok(())
}

fn entry_is_ours(entry: &Value) -> bool {
    if let Some(command) = entry.get("command").and_then(|c| c.as_str()) {
        return is_ours_command(command);
    }
    if let Some(hooks) = entry.get("hooks").and_then(|h| h.as_array()) {
        for hook in hooks {
            if let Some(command) = hook.get("command").and_then(|c| c.as_str()) {
                if is_ours_command(command) {
                    return true;
                }
            }
        }
    }
    false
}

fn is_ours_command(command: &str) -> bool {
    command.contains("claude-roguelike")
}
