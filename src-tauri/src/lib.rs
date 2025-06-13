mod commands;
mod docker;
mod helm;
mod kubernetes;
mod utils;
mod webhook;

use commands::*;
use utils::init_logger;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager};

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let open_dashboard =
        MenuItem::with_id(app, "open_dashboard", "Open Dashboard", true, None::<&str>)?;
    let containers = MenuItem::with_id(app, "containers", "Containers", true, None::<&str>)?;
    let images = MenuItem::with_id(app, "images", "Images", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&open_dashboard, &containers, &images, &separator, &quit],
    )?;

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .tooltip("DocSee - Docker Management")
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            match id {
                "open_dashboard" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "containers" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = app.emit("tray-navigate", "/containers");
                    }
                }
                "images" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                        let _ = app.emit("tray-navigate", "/images");
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_logger();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            setup_tray(app).expect("failed to setup system tray");
            Ok(())
        })
        .on_window_event(|window, event| {
            // close pe app band mat karo, bas window chhupa do - tray se wapas aayega
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            // System commands
            connect_docker,
            disconnect_docker,
            get_docker_connection_status,
            get_system_info,
            get_system_stats,
            test_docker_connection,
            get_system_df_cmd,
            system_prune_cmd,
            // Event commands
            get_docker_events_cmd,
            // Container commands
            get_containers,
            get_container_details,
            start_container_cmd,
            stop_container_cmd,
            restart_container_cmd,
            remove_container_cmd,
            kill_container_cmd,
            get_container_stats_cmd,
            get_container_logs_cmd,
            exec_container_cmd,
            create_container_cmd,
            pause_container_cmd,
            unpause_container_cmd,
            rename_container_cmd,
            commit_container_cmd,
            update_container_resources_cmd,
            export_container_cmd,
            import_container_cmd,
            // Streaming commands
            start_log_stream_cmd,
            stop_log_stream_cmd,
            start_stats_stream_cmd,
            stop_stats_stream_cmd,
            // Image commands
            get_images,
            get_image_details,
            remove_image_cmd,
            pull_image_cmd,
            get_image_history_cmd,
            tag_image_cmd,
            build_image_cmd,
            prune_images_cmd,
            scan_image_cmd,
            push_image_cmd,
            save_image_cmd,
            load_image_cmd,
            // Compose commands
            list_compose_projects_cmd,
            compose_up_cmd,
            compose_down_cmd,
            compose_restart_cmd,
            // Network commands
            get_networks,
            get_network_details,
            remove_network_cmd,
            prune_networks_cmd,
            create_network_cmd,
            connect_network_cmd,
            disconnect_network_cmd,
            // Volume commands
            get_volumes,
            get_volume_details,
            remove_volume_cmd,
            prune_volumes_cmd,
            create_volume_cmd,
            browse_volume_cmd,
            read_volume_file_cmd,
            // Registry commands
            search_registry_cmd,
            get_registry_tags_cmd,
            // Context commands
            list_contexts_cmd,
            switch_context_cmd,
            connect_docker_with_host,
            // Compose file commands
            read_compose_file_cmd,
            write_compose_file_cmd,
            validate_compose_file_cmd,
            // Volume backup commands
            export_volume_cmd,
            import_volume_cmd,
            // Conversion commands
            container_to_compose_cmd,
            // PTY commands
            start_pty_session_cmd,
            write_pty_input_cmd,
            resize_pty_cmd,
            stop_pty_session_cmd,
            attach_container_cmd,
            detach_container_cmd,
            // Kubernetes commands
            check_kubectl_cmd,
            get_k8s_contexts_cmd,
            switch_k8s_context_cmd,
            get_k8s_namespaces_cmd,
            get_k8s_pods_cmd,
            get_k8s_pod_logs_cmd,
            describe_k8s_resource_cmd,
            get_k8s_deployments_cmd,
            get_k8s_services_cmd,
            delete_k8s_resource_cmd,
            scale_k8s_deployment_cmd,
            restart_k8s_deployment_cmd,
            start_k8s_exec_cmd,
            write_k8s_exec_input_cmd,
            stop_k8s_exec_cmd,
            // Helm commands
            check_helm_cmd,
            list_helm_releases_cmd,
            install_helm_chart_cmd,
            upgrade_helm_release_cmd,
            uninstall_helm_release_cmd,
            rollback_helm_release_cmd,
            get_helm_history_cmd,
            list_helm_repos_cmd,
            add_helm_repo_cmd,
            update_helm_repos_cmd,
            search_helm_charts_cmd,
            get_helm_values_cmd,
            // Swarm commands
            get_swarm_info_cmd,
            list_swarm_nodes_cmd,
            list_swarm_services_cmd,
            get_service_logs_cmd,
            scale_service_cmd,
            deploy_stack_cmd,
            remove_stack_cmd,
            list_stacks_cmd,
            // Auto-update commands
            check_image_update_cmd,
            auto_update_container_cmd,
            // Compose watch commands
            start_compose_watch_cmd,
            stop_compose_watch_cmd,
            // Build stream commands
            build_image_stream_cmd,
            stop_build_stream_cmd,
            // Container filesystem diff
            get_container_diff_cmd,
            // Restart policy
            update_restart_policy_cmd,
            // Buildx multi-platform builds
            buildx_build_cmd,
            // App update checker
            check_app_update_cmd,
            // Webhook / REST API commands
            start_webhook_server_cmd,
            stop_webhook_server_cmd,
            get_webhook_status_cmd,
            // SBOM
            sbom_image_cmd,
            // Recording commands
            start_recording_cmd,
            stop_recording_cmd,
            list_recordings_cmd,
            get_recording_cmd,
            delete_recording_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
