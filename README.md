# aralez-json-logger

`aralez-json-logger` is a fully structured JSON logging plugin designed for the aralez reverse proxy.

It intercepts both system logs and access logs, outputting them in a unified JSON format. Engineered with performance in mind, it utilizes a zero-allocation custom encoder to stream logs directly to the output buffer without unnecessary heap memory allocation.

## Features
- **Full JSON Logging:** Outputs both system logs (e.g., `info!`, `error!`) and access logs in a strict, parseable JSON format, making it instantly compatible with log aggregators like Datadog, Elasticsearch, and CloudWatch.
- **Zero-Allocation Architecture:** Implements a custom `log4rs` Encoder that leverages `serde` and direct buffer writing. It formats timestamps, levels, and messages without generating intermediate `String` objects, ensuring minimal latency in high-throughput environments.
- **Log Rolling & Compression:** Built on top of `log4rs` rolling file appenders. It supports fixed-window log rolling based on file size, automatic retention management, and optional `gzip` compression for archived logs. (Follows the current CoreLogic specifications)
- **Access Level Control:** Granular control over access log output (e.g., logging all requests, only errors, or disabling access logs entirely) without affecting standard system logs. (Follows the current CoreLogic specifications)
- **Plug & Play:** Integrates seamlessly via the `inventory` plugin system. Simply configure it, and it will be dynamically loaded and registered automatically.

## Logging Behavior

- **File Output:** If `file_location` is specified, logs are written to the file system with the configured rolling and retention policies.
- **Standard Output (Fallback):** If no `file_location` is provided, logs are automatically routed to `stdout` using a console appender, which is ideal for containerized environments like Docker or Kubernetes.

## Configuration
You can configure this plugin using your application's configuration file (compatible with `noyalib` / YAML structures). 

## Configuration Items

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `log_level` | String | Required | `"info"` | The minimum severity level for system logs (`"trace"`, `"debug"`, `"info"`, `"warn"`, `"error"`, `"off"`). |
| `access_log` | String | Required | - | Defines which access logs to record. Options: `"all"` (log every request), `"error"` (log only 400-599 status codes), `"none"` (disable access logs). |
| `log_file` | String | Optional | - | the location of log file. If this entry does not exist logs will be emitted to `stdout`. |
| `options` | Object | Optional | - | Additional settings |
| `└─logger` | Object | Optional | - | Additional settings for the logger. |
| `  └─compress` | String | Optional | `"No"` | Set to `"compress"` to enable gzip compression for rolled over log files (`.gz`). |
| `  └─size_mb` | Integer| Optional | `100` | The maximum size of a single log file in megabytes before it is rolled over. |
| `  └─keep` | Integer| Optional | `5` | The maximum number of old log files to retain. |

## Configuration Example (YAML)
### main.yaml
#### 1. Rolling File Output (with compression)
```yaml
log_level: "info"
access_level: "all"
file_location: "/var/log/aralez/proxy.log"
options:
  logger:
    compress: "compress"
    size_mb: 50
    keep: 10
```

#### 2. Containerized Environment (stdout only)
```yaml
log_level: "warn"
access_level: "error"
```

## License

Licensed under the Apache License, Version 2.0.
