use crate::utils::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposeConversionResult {
    pub yaml: String,
    pub warnings: Vec<String>,
}

/// takes a container inspect json and spits out a docker-compose v3.8 yaml string.
/// hand-rolled string building, no yaml lib, so watch out for quoting edge cases.
pub fn container_to_compose(inspect_json: serde_json::Value) -> Result<ComposeConversionResult> {
    let mut warnings: Vec<String> = Vec::new();
    let mut lines: Vec<String> = Vec::new();

    // docker naam ke aage '/' lagata hai, use hata do
    let raw_name = inspect_json
        .get("Name")
        .and_then(|v| v.as_str())
        .unwrap_or("service");
    let service_name = raw_name.trim_start_matches('/').replace(['/', '.'], "-");
    let service_name = if service_name.is_empty() {
        "service".to_string()
    } else {
        service_name
    };

    lines.push("version: \"3.8\"".to_string());
    lines.push(String::new());
    lines.push("services:".to_string());
    lines.push(format!("  {}:", service_name));

    let image = inspect_json
        .pointer("/Config/Image")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !image.is_empty() {
        lines.push(format!("    image: {}", yaml_quote(image)));
    } else {
        warnings.push("No image found in container config".to_string());
    }

    if !service_name.is_empty() {
        lines.push(format!("    container_name: {}", yaml_quote(&service_name)));
    }

    let hostname = inspect_json
        .pointer("/Config/Hostname")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    // agar hostname short hex hai to ye docker ka auto container-id hostname hai, isko skip karo
    if !hostname.is_empty()
        && hostname.len() <= 32
        && hostname.chars().all(|c| c.is_ascii_hexdigit())
    {
    } else if !hostname.is_empty() {
        lines.push(format!("    hostname: {}", yaml_quote(hostname)));
    }

    if let Some(cmd) = inspect_json.pointer("/Config/Cmd") {
        if let Some(arr) = cmd.as_array() {
            if !arr.is_empty() {
                let cmd_parts: Vec<String> = arr
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                if cmd_parts.len() == 1 {
                    lines.push(format!("    command: {}", yaml_quote(&cmd_parts[0])));
                } else {
                    lines.push("    command:".to_string());
                    for part in &cmd_parts {
                        lines.push(format!("      - {}", yaml_quote(part)));
                    }
                }
            }
        }
    }

    if let Some(ep) = inspect_json.pointer("/Config/Entrypoint") {
        if let Some(arr) = ep.as_array() {
            if !arr.is_empty() {
                let ep_parts: Vec<String> = arr
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                if ep_parts.len() == 1 {
                    lines.push(format!("    entrypoint: {}", yaml_quote(&ep_parts[0])));
                } else {
                    lines.push("    entrypoint:".to_string());
                    for part in &ep_parts {
                        lines.push(format!("      - {}", yaml_quote(part)));
                    }
                }
            }
        }
    }

    let working_dir = inspect_json
        .pointer("/Config/WorkingDir")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !working_dir.is_empty() {
        lines.push(format!("    working_dir: {}", yaml_quote(working_dir)));
    }

    if let Some(env) = inspect_json.pointer("/Config/Env") {
        if let Some(arr) = env.as_array() {
            if !arr.is_empty() {
                lines.push("    environment:".to_string());
                for var in arr {
                    if let Some(s) = var.as_str() {
                        lines.push(format!("      - {}", yaml_quote(s)));
                    }
                }
            }
        }
    }

    let mut port_lines: Vec<String> = Vec::new();
    if let Some(port_bindings) = inspect_json.pointer("/HostConfig/PortBindings") {
        if let Some(obj) = port_bindings.as_object() {
            for (container_port, bindings) in obj {
                if let Some(arr) = bindings.as_array() {
                    for binding in arr {
                        let host_ip = binding.get("HostIp").and_then(|v| v.as_str()).unwrap_or("");
                        let host_port = binding
                            .get("HostPort")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");

                        if !host_port.is_empty() {
                            // key "80/tcp" jaisa aata hai, port aur proto alag karo
                            let cp = container_port.split('/').next().unwrap_or(container_port);
                            let protocol = container_port.split('/').nth(1).unwrap_or("tcp");

                            let port_str = if !host_ip.is_empty() && host_ip != "0.0.0.0" {
                                if protocol != "tcp" {
                                    format!("\"{}:{}:{}/{}\"", host_ip, host_port, cp, protocol)
                                } else {
                                    format!("\"{}:{}:{}\"", host_ip, host_port, cp)
                                }
                            } else if protocol != "tcp" {
                                format!("\"{}:{}/{}\"", host_port, cp, protocol)
                            } else {
                                format!("\"{}:{}\"", host_port, cp)
                            };
                            port_lines.push(port_str);
                        }
                    }
                }
            }
        }
    }
    if !port_lines.is_empty() {
        lines.push("    ports:".to_string());
        for p in &port_lines {
            lines.push(format!("      - {}", p));
        }
    }

    // both bind and named volumes come out of Mounts
    if let Some(mounts) = inspect_json.get("Mounts") {
        if let Some(arr) = mounts.as_array() {
            let mut volume_lines: Vec<String> = Vec::new();
            let mut named_volumes: Vec<String> = Vec::new();

            for mount in arr {
                let mount_type = mount.get("Type").and_then(|v| v.as_str()).unwrap_or("");
                let source = mount.get("Source").and_then(|v| v.as_str()).unwrap_or("");
                let destination = mount
                    .get("Destination")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let rw = mount.get("RW").and_then(|v| v.as_bool()).unwrap_or(true);

                if destination.is_empty() {
                    continue;
                }

                match mount_type {
                    "bind" => {
                        let mode = if rw { "" } else { ":ro" };
                        volume_lines.push(format!("\"{}:{}{}\"", source, destination, mode));
                    }
                    "volume" => {
                        let vol_name = mount.get("Name").and_then(|v| v.as_str()).unwrap_or(source);
                        let mode = if rw { "" } else { ":ro" };
                        volume_lines.push(format!("\"{}:{}{}\"", vol_name, destination, mode));
                        if !vol_name.is_empty() {
                            named_volumes.push(vol_name.to_string());
                        }
                    }
                    "tmpfs" => {
                        // compose mein tmpfs ka syntax alag hai, isliye warning daal do
                        warnings.push(format!(
                            "tmpfs mount at {} converted; verify tmpfs options manually",
                            destination
                        ));
                        volume_lines.push(format!("\"{}\"", destination));
                    }
                    other => {
                        warnings.push(format!(
                            "Unsupported mount type '{}' at {}; skipped",
                            other, destination
                        ));
                    }
                }
            }

            if !volume_lines.is_empty() {
                lines.push("    volumes:".to_string());
                for v in &volume_lines {
                    lines.push(format!("      - {}", v));
                }
            }

            // named volumes need a top-level volumes: block, mark them external
            if !named_volumes.is_empty() {
                lines.push(String::new());
                lines.push("volumes:".to_string());
                for nv in &named_volumes {
                    lines.push(format!("  {}:", nv));
                    lines.push("    external: true".to_string());
                }
            }
        }
    }

    if let Some(restart_policy) = inspect_json.pointer("/HostConfig/RestartPolicy") {
        let name = restart_policy
            .get("Name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let max_retry = restart_policy
            .get("MaximumRetryCount")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        match name {
            "always" => lines.push("    restart: always".to_string()),
            "unless-stopped" => lines.push("    restart: unless-stopped".to_string()),
            "on-failure" => {
                if max_retry > 0 {
                    lines.push(format!("    restart: \"on-failure:{}\"", max_retry));
                } else {
                    lines.push("    restart: on-failure".to_string());
                }
            }
            "" | "no" => {
                lines.push("    restart: \"no\"".to_string());
            }
            other => {
                warnings.push(format!("Unknown restart policy '{}'; using 'no'", other));
                lines.push("    restart: \"no\"".to_string());
            }
        }
    }

    let network_mode = inspect_json
        .pointer("/HostConfig/NetworkMode")
        .and_then(|v| v.as_str())
        .unwrap_or("default");
    match network_mode {
        "default" | "bridge" | "" => {
            // this is compose default anyway, nothing to write
        }
        "host" => lines.push("    network_mode: host".to_string()),
        "none" => lines.push("    network_mode: none".to_string()),
        other => {
            if other.starts_with("container:") {
                lines.push(format!("    network_mode: \"{}\"", other));
                warnings.push(format!(
                    "Container network mode '{}' may need adjustment in compose",
                    other
                ));
            } else {
                // anything else, treat as a custom network name
                lines.push("    networks:".to_string());
                lines.push(format!("      - {}", other));
            }
        }
    }

    if let Some(labels) = inspect_json.pointer("/Config/Labels") {
        if let Some(obj) = labels.as_object() {
            // drop docker/opencontainers internal labels, keep only user ones
            let user_labels: Vec<(&String, &serde_json::Value)> = obj
                .iter()
                .filter(|(k, _)| {
                    !k.starts_with("com.docker.")
                        && !k.starts_with("org.opencontainers.")
                        && !k.starts_with("desktop.docker.")
                        && !k.starts_with("maintainer")
                })
                .collect();

            if !user_labels.is_empty() {
                lines.push("    labels:".to_string());
                for (key, value) in &user_labels {
                    let val_str = value.as_str().unwrap_or("");
                    lines.push(format!("      {}: {}", key, yaml_quote(val_str)));
                }
            }
        }
    }

    // memory/cpu limits -> deploy.resources block
    let memory = inspect_json
        .pointer("/HostConfig/Memory")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let nano_cpus = inspect_json
        .pointer("/HostConfig/NanoCpus")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let cpu_shares = inspect_json
        .pointer("/HostConfig/CpuShares")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let mem_reservation = inspect_json
        .pointer("/HostConfig/MemoryReservation")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    if memory > 0 || nano_cpus > 0 || cpu_shares > 0 || mem_reservation > 0 {
        lines.push("    deploy:".to_string());
        lines.push("      resources:".to_string());
        lines.push("        limits:".to_string());
        if memory > 0 {
            lines.push(format!("          memory: {}", format_memory(memory)));
        }
        if nano_cpus > 0 {
            let cpus = nano_cpus as f64 / 1_000_000_000.0;
            lines.push(format!("          cpus: \"{:.2}\"", cpus));
        }
        if mem_reservation > 0 {
            lines.push("        reservations:".to_string());
            lines.push(format!(
                "          memory: {}",
                format_memory(mem_reservation)
            ));
        }
        if cpu_shares > 0 && cpu_shares != 1024 {
            // compose v3 deploy mein cpu_shares ka direct field nahi hai, isliye warn kar do
            warnings.push(format!(
                "cpu_shares ({}) is not directly supported in compose v3 deploy; use cpus instead",
                cpu_shares
            ));
        }
    }

    if let Some(hc) = inspect_json.pointer("/Config/Healthcheck") {
        let test = hc.get("Test").and_then(|v| v.as_array());
        if let Some(test_arr) = test {
            let test_parts: Vec<&str> = test_arr.iter().filter_map(|v| v.as_str()).collect();

            if !test_parts.is_empty() {
                lines.push("    healthcheck:".to_string());

                if test_parts[0] == "NONE" {
                    lines.push("      disable: true".to_string());
                } else if test_parts[0] == "CMD-SHELL" && test_parts.len() > 1 {
                    lines.push(format!(
                        "      test: [\"CMD-SHELL\", {}]",
                        yaml_quote(test_parts[1])
                    ));
                } else if test_parts[0] == "CMD" {
                    let cmd_parts: Vec<String> =
                        test_parts[1..].iter().map(|s| yaml_quote(s)).collect();
                    lines.push(format!("      test: [\"CMD\", {}]", cmd_parts.join(", ")));
                }

                // docker inhe nanoseconds mein deta hai, isliye /1e9 karke seconds banate hain
                if let Some(interval) = hc.get("Interval").and_then(|v| v.as_i64()) {
                    if interval > 0 {
                        lines.push(format!("      interval: {}s", interval / 1_000_000_000));
                    }
                }
                if let Some(timeout) = hc.get("Timeout").and_then(|v| v.as_i64()) {
                    if timeout > 0 {
                        lines.push(format!("      timeout: {}s", timeout / 1_000_000_000));
                    }
                }
                if let Some(retries) = hc.get("Retries").and_then(|v| v.as_i64()) {
                    if retries > 0 {
                        lines.push(format!("      retries: {}", retries));
                    }
                }
                if let Some(sp) = hc.get("StartPeriod").and_then(|v| v.as_i64()) {
                    if sp > 0 {
                        lines.push(format!("      start_period: {}s", sp / 1_000_000_000));
                    }
                }
            }
        }
    }

    let user = inspect_json
        .pointer("/Config/User")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !user.is_empty() {
        lines.push(format!("    user: {}", yaml_quote(user)));
    }

    let stdin_open = inspect_json
        .pointer("/Config/OpenStdin")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let tty = inspect_json
        .pointer("/Config/Tty")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if stdin_open {
        lines.push("    stdin_open: true".to_string());
    }
    if tty {
        lines.push("    tty: true".to_string());
    }

    let privileged = inspect_json
        .pointer("/HostConfig/Privileged")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if privileged {
        lines.push("    privileged: true".to_string());
        warnings.push("Container runs in privileged mode".to_string());
    }

    // trailing newline
    lines.push(String::new());

    let yaml = lines.join("\n");

    Ok(ComposeConversionResult { yaml, warnings })
}

/// bytes ko compose wale "512M"/"1G" format mein badalta hai
fn format_memory(bytes: i64) -> String {
    if bytes <= 0 {
        return "0".to_string();
    }
    let bytes = bytes as u64;
    if bytes % (1024 * 1024 * 1024) == 0 {
        format!("{}G", bytes / (1024 * 1024 * 1024))
    } else if bytes % (1024 * 1024) == 0 {
        format!("{}M", bytes / (1024 * 1024))
    } else if bytes % 1024 == 0 {
        format!("{}K", bytes / 1024)
    } else {
        format!("{}", bytes)
    }
}

/// yaml value ko quote karta hai agar usme koi special char ho
fn yaml_quote(s: &str) -> String {
    if s.is_empty() {
        return "\"\"".to_string();
    }
    // agar in chars mein se koi hai to yaml galat parse kar sakta hai, quote kar do
    let needs_quoting = s.contains(':')
        || s.contains('#')
        || s.contains('\'')
        || s.contains('"')
        || s.contains('{')
        || s.contains('}')
        || s.contains('[')
        || s.contains(']')
        || s.contains(',')
        || s.contains('&')
        || s.contains('*')
        || s.contains('?')
        || s.contains('|')
        || s.contains('-')
        || s.contains('<')
        || s.contains('>')
        || s.contains('=')
        || s.contains('!')
        || s.contains('%')
        || s.contains('@')
        || s.contains('`')
        || s.contains('\\')
        || s.starts_with(' ')
        || s.ends_with(' ')
        || s == "true"
        || s == "false"
        || s == "null"
        || s == "yes"
        || s == "no";

    if needs_quoting {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_conversion() {
        let inspect = serde_json::json!({
            "Name": "/my-nginx",
            "Config": {
                "Image": "nginx:latest",
                "Env": ["FOO=bar"],
                "Cmd": null,
                "Labels": {},
                "Hostname": "abc123",
                "WorkingDir": "",
                "OpenStdin": false,
                "Tty": false
            },
            "HostConfig": {
                "PortBindings": {
                    "80/tcp": [{"HostIp": "", "HostPort": "8080"}]
                },
                "RestartPolicy": {"Name": "always", "MaximumRetryCount": 0},
                "NetworkMode": "bridge",
                "Memory": 0,
                "NanoCpus": 0,
                "CpuShares": 0,
                "MemoryReservation": 0,
                "Privileged": false
            },
            "Mounts": []
        });

        let result = container_to_compose(inspect).unwrap();
        assert!(result.yaml.contains("nginx:latest"));
        assert!(result.yaml.contains("8080"));
        assert!(result.yaml.contains("restart: always"));
    }

    #[test]
    fn test_format_memory() {
        assert_eq!(format_memory(1073741824), "1G");
        assert_eq!(format_memory(536870912), "512M");
        assert_eq!(format_memory(1048576), "1M");
    }

    #[test]
    fn test_yaml_quote() {
        assert_eq!(yaml_quote("simple"), "simple");
        assert_eq!(yaml_quote("has:colon"), "\"has:colon\"");
        assert_eq!(yaml_quote(""), "\"\"");
        assert_eq!(yaml_quote("true"), "\"true\"");
    }
}
