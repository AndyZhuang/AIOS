#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod commands;
mod llm;
mod memory;
mod scheduler;
mod security;
mod tools;

use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    Manager,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use agents::AgentsState;
use commands::*;
use memory::MemoryStore;

pub struct AppState {
    pub agents: Mutex<AgentsState>,
    pub memory: Mutex<MemoryStore>,
}

fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .init();

    info!("Starting AgentOS Desktop v0.1.0");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            info!("Setting up AgentOS Desktop...");

            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            if let Some(icon) = app.default_window_icon() {
                let _ = tauri::tray::TrayIconBuilder::new()
                    .icon(icon.clone())
                    .menu(&menu)
                    .menu_on_left_click(false)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "quit" => {
                            info!("Quit requested from tray");
                            app.exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        _ => {}
                    })
                    .build(app);
            }

            info!("Tray icon created");

            Ok(())
        })
        .manage(AppState {
            agents: Mutex::new(AgentsState::new()),
            memory: Mutex::new(MemoryStore::new().expect("Failed to initialize memory store")),
        })
        .invoke_handler(tauri::generate_handler![
            get_agents,
            start_agent,
            stop_agent,
            get_agent_status,
            send_message,
            get_conversation_history,
            get_memory,
            search_memory,
            store_memory,
            get_llm_providers,
            configure_llm,
            get_config,
            save_config,
            get_activities,
            add_activity,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
