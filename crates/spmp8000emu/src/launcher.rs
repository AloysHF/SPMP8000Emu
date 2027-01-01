//! GUI launcher used when `spmp8000-emu` is started without command-line arguments.
//!
//! Any argument (including `--help`, `--version`, a game path, or a headless
//! flag) keeps the existing CLI path untouched. Only the bare executable opens
//! the shared [`emu_shell`] window, which spawns this same executable with
//! explicit CLI arguments.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::CommandFactory;
use emu_shell::{ArgCategory, ArgSpec, FirmwareState, LaunchRequest, LauncherSpec, SystemDirMode};

/// Open the launcher window.
pub fn run() -> anyhow::Result<()> {
    emu_shell::run(launcher_spec()).map_err(anyhow::Error::msg)
}

fn launcher_spec() -> LauncherSpec {
    LauncherSpec {
        app_id: "spmp8000emu",
        window_title: "SPMP8000Emu 启动器".to_string(),
        heading: "SPMP8000Emu 启动器".to_string(),
        intro: "选择游戏文件 (.bin) 后启动。命令行用法保持不变：spmp8000-emu --help。".to_string(),
        models: Vec::new(),
        default_model: None,
        system_dir_mode: SystemDirMode::Hidden,
        default_system_dir: PathBuf::new(),
        system_dir_label: "系统目录".to_string(),
        firmware_hint: String::new(),
        game_label: "游戏文件 (.bin)".to_string(),
        game_extensions: vec!["bin".to_string()],
        allow_launch_without_game: false,
        game_accepts_directory: false,
        args: cli_arg_specs(),
        firmware_check: firmware_state,
        build_args,
    }
}

struct ArgMeta {
    help: &'static str,
    value_hint: Option<&'static str>,
    category: ArgCategory,
}

fn arg_meta(long: &str) -> Option<ArgMeta> {
    let (help, value_hint, category) = match long {
        "scale" => ("窗口缩放倍数（1–8）", Some("1–8"), ArgCategory::Interactive),
        "fullscreen" => ("全屏启动", None, ArgCategory::Interactive),
        "filter" => (
            "显示缩放滤镜（nearest、bilinear、bicubic 或 xbrz）",
            Some("滤镜"),
            ArgCategory::Interactive,
        ),
        "volume" => ("音量（0–100）", Some("0–100"), ArgCategory::Interactive),
        "swap-ox" => ("交换模拟的 O、X 按钮", None, ArgCategory::Interactive),
        "no-gamepad" => (
            "禁用物理手柄输入（键盘仍可用）",
            None,
            ArgCategory::Interactive,
        ),
        "remap" => (
            "重映射逻辑按钮（格式 按钮:按键，可重复）",
            Some("BUTTON:KEY"),
            ArgCategory::Interactive,
        ),
        "show-gamepad" => (
            "在游戏画面上显示逻辑按钮状态",
            None,
            ArgCategory::Interactive,
        ),
        "cheat" => (
            "冻结内存地址或 ARM 寄存器（金手指规则，可重复）",
            Some("规则"),
            ArgCategory::Interactive,
        ),
        "debug-logging" => ("启用 CPU 与 HLE 调试日志", None, ArgCategory::Interactive),
        "unknown-instruction-policy" => (
            "遇到未知 ARM 指令时的处理方式（stop 停止，skip 跳过）",
            Some("策略"),
            ArgCategory::Interactive,
        ),
        "headless" => ("不打开窗口运行", None, ArgCategory::Batch),
        "frames" => ("无界面模式运行的帧数", Some("帧数"), ArgCategory::Batch),
        "screenshot" => (
            "运行 N 帧后截图并退出（保存为 PNG）",
            Some("PNG 路径"),
            ArgCategory::Batch,
        ),
        "screenshot-frames" => ("截图前运行的帧数", Some("帧数"), ArgCategory::Batch),
        _ => return None,
    };
    Some(ArgMeta {
        help,
        value_hint,
        category,
    })
}

/// Build the launcher's option list from the real CLI definition so the
/// picker, autocomplete and validation never drift from `spmp8000-emu --help`.
fn cli_arg_specs() -> Vec<ArgSpec> {
    let command = crate::standalone::cli::Cli::command();
    let mut specs = Vec::new();
    for arg in command.get_arguments() {
        let id = arg.get_id().as_str();
        if arg.is_positional() || arg.is_hide_set() || matches!(id, "help" | "version") {
            continue;
        }
        let Some(long) = arg.get_long() else {
            continue;
        };
        let meta = arg_meta(long);
        let takes_value = arg.get_action().takes_values();
        let category = meta
            .as_ref()
            .map(|meta| meta.category)
            .unwrap_or(ArgCategory::Interactive);
        let value_name = if takes_value {
            Some(
                meta.as_ref()
                    .and_then(|meta| meta.value_hint)
                    .map(str::to_string)
                    .or_else(|| {
                        arg.get_value_names()
                            .and_then(|names| names.first())
                            .map(|name| name.to_string())
                    })
                    .unwrap_or_else(|| id.to_ascii_uppercase()),
            )
        } else {
            None
        };
        let choices = arg
            .get_possible_values()
            .into_iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| value.get_name().to_string())
            .collect();
        let default = arg
            .get_default_values()
            .first()
            .map(|value| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty());
        let help = meta
            .as_ref()
            .map(|meta| meta.help.to_string())
            .or_else(|| arg.get_help().map(|help| help.to_string()))
            .unwrap_or_default();
        let multiple = matches!(
            arg.get_action(),
            clap::ArgAction::Append | clap::ArgAction::Count
        );
        specs.push(ArgSpec {
            long: long.to_string(),
            short: arg.get_short(),
            takes_value,
            value_name,
            choices,
            default,
            multiple,
            help,
            category,
        });
    }
    specs
}

fn firmware_state(_model_id: &str, _system_dir: &Path) -> FirmwareState {
    FirmwareState::NotRequired
}

fn build_args(request: &LaunchRequest) -> Vec<OsString> {
    let mut args = Vec::new();
    if let Some(game) = &request.game_file {
        args.push(game.as_os_str().to_os_string());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_args_passes_only_the_game_path() {
        let request = LaunchRequest {
            model: None,
            system_dir: PathBuf::from("ignored/system"),
            game_file: Some(PathBuf::from("D:/games/demo.bin")),
            firmware_only: false,
        };
        assert_eq!(
            build_args(&request),
            vec![OsString::from("D:/games/demo.bin")]
        );
    }

    #[test]
    fn build_args_without_game_is_empty() {
        let request = LaunchRequest {
            model: None,
            system_dir: PathBuf::new(),
            game_file: None,
            firmware_only: false,
        };
        assert!(build_args(&request).is_empty());
    }

    #[test]
    fn firmware_state_is_not_required() {
        assert_eq!(
            firmware_state("", Path::new("missing-system")),
            FirmwareState::NotRequired
        );
    }

    #[test]
    fn launcher_spec_has_no_models_or_system_directory() {
        let spec = launcher_spec();
        assert!(spec.models.is_empty());
        assert_eq!(spec.default_model, None);
        assert_eq!(spec.system_dir_mode, SystemDirMode::Hidden);
        assert!(spec.default_system_dir.as_os_str().is_empty());
        assert!(spec.firmware_hint.is_empty());
        assert_eq!(spec.game_extensions, ["bin"]);
        assert!(!spec.allow_launch_without_game);
        assert!(!spec.game_accepts_directory);
    }

    #[test]
    fn arg_specs_cover_every_cli_option() {
        let specs = cli_arg_specs();
        let mut cli_longs: Vec<String> = crate::standalone::cli::Cli::command()
            .get_arguments()
            .filter(|arg| !arg.is_positional() && !arg.is_hide_set())
            .filter_map(|arg| arg.get_long().map(str::to_string))
            .filter(|long| long != "help" && long != "version")
            .collect();
        cli_longs.sort();
        let mut spec_longs: Vec<String> = specs.iter().map(|spec| spec.long.clone()).collect();
        spec_longs.sort();
        assert_eq!(spec_longs, cli_longs);

        let fullscreen = specs
            .iter()
            .find(|spec| spec.long == "fullscreen")
            .expect("--fullscreen missing");
        assert_eq!(fullscreen.short, Some('f'));
        assert!(!fullscreen.takes_value);
        assert_eq!(fullscreen.category, ArgCategory::Interactive);
        assert!(fullscreen.help.contains("全屏"));

        let scale = specs
            .iter()
            .find(|spec| spec.long == "scale")
            .expect("--scale missing");
        assert_eq!(scale.short, Some('s'));
        assert!(scale.takes_value);
        assert_eq!(scale.value_name.as_deref(), Some("1–8"));
        assert_eq!(scale.default.as_deref(), Some("1"));

        let filter = specs
            .iter()
            .find(|spec| spec.long == "filter")
            .expect("--filter missing");
        assert_eq!(filter.default.as_deref(), Some("nearest"));
        assert_eq!(filter.choices, ["nearest", "bilinear", "bicubic", "xbrz"]);

        let policy = specs
            .iter()
            .find(|spec| spec.long == "unknown-instruction-policy")
            .expect("--unknown-instruction-policy missing");
        assert_eq!(policy.default.as_deref(), Some("stop"));
        assert_eq!(policy.choices, ["stop", "skip"]);

        let cheat = specs
            .iter()
            .find(|spec| spec.long == "cheat")
            .expect("--cheat missing");
        assert!(cheat.multiple);

        let remap = specs
            .iter()
            .find(|spec| spec.long == "remap")
            .expect("--remap missing");
        assert!(remap.multiple);
        assert_eq!(remap.value_name.as_deref(), Some("BUTTON:KEY"));

        let screenshot = specs
            .iter()
            .find(|spec| spec.long == "screenshot")
            .expect("--screenshot missing");
        assert_eq!(screenshot.short, Some('S'));
        assert_eq!(screenshot.category, ArgCategory::Batch);

        let headless = specs
            .iter()
            .find(|spec| spec.long == "headless")
            .expect("--headless missing");
        assert_eq!(headless.category, ArgCategory::Batch);
    }
}
