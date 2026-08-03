use aralez_spec::{AccessLogger, LogMessage, LoggerPluginEntry};
use log::{info, LevelFilter};
use log4rs::{
    append::{
        console::ConsoleAppender,
        rolling_file::{
            policy::compound::{
                roll::fixed_window::FixedWindowRoller,
                trigger::size::SizeTrigger,
                CompoundPolicy,
            },
            RollingFileAppender,
        },
    },
    config::{Appender, Config as Log4rsConfig, Root},
    encode::{Encode, Write},

};
use serde::ser::{Serialize, SerializeStruct, Serializer};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub enum LogLevel {
    Access,
    Error,
    None,
}

pub struct LoggerPlugin {
    access_log_level: LogLevel,
}

#[derive(serde::Deserialize)]
pub struct RollingRule {
    compress: String,
    size_mb: u64,
    keep: u32,
}

struct LogRecord<'a> {
    timestamp: chrono::DateTime<chrono::Utc>,
    level: log::Level,
    target: &'a str,
    args: &'a std::fmt::Arguments<'a>,
}

struct DisplayWrapper<T>(T);

impl<T: std::fmt::Display> Serialize for DisplayWrapper<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(&self.0)
    }
}

impl<'a> Serialize for LogRecord<'a> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("LogRecord", 4)?;

        state.serialize_field(
            "timestamp",
            &DisplayWrapper(self.timestamp.format("%Y-%m-%dT%H:%M:%S%.3fZ")),
        )?;
        state.serialize_field("level", self.level.as_str())?;
        state.serialize_field("target", self.target)?;
        state.serialize_field("message", &DisplayWrapper(self.args))?;
        state.end()
    }
}

#[derive(Debug)]
pub struct JsonEncoder;

impl Encode for JsonEncoder {
    fn encode(
        &self,
        w: &mut dyn Write,
        record: &log::Record,
    ) -> Result<(), anyhow::Error> {
        let log_entry = LogRecord {
            timestamp: chrono::Utc::now(),
            level: record.level(),
            target: record.target(),
            args: record.args(),
        };

        serde_json::to_writer(&mut *w, &log_entry)?;
        w.write_all(b"\n")?;
        Ok(())
    }
}

impl LoggerPlugin {
    pub fn initialize(
        log_level: &str,
        file_location: Option<String>,
        access_level_str: &str,
        option: Option<noyalib::Value>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let level_filter = match log_level {
            "info" => LevelFilter::Info,
            "error" => LevelFilter::Error,
            "warn" => LevelFilter::Warn,
            "debug" => LevelFilter::Debug,
            "trace" => LevelFilter::Trace,
            "off" => LevelFilter::Off,
            _ => {
                println!("Error reading log level, defaulting to: INFO");
                LevelFilter::Info
            }
        };

        let access_log_level = match access_level_str {
            "all" => LogLevel::Access,
            "error" => LogLevel::Error,
            _ => LogLevel::None,
        };

        let rolling_rule: Option<RollingRule> = match option {
            Some(rule) => noyalib::from_value(&rule).ok(),
            None => None,
        };

        if let Some(ref location) = file_location {
            let compress = rolling_rule
                .as_ref()
                .map(|r| r.compress.as_str())
                .unwrap_or("No");

            let size_mb: u64 = rolling_rule.as_ref().map(|r| r.size_mb).unwrap_or(100);
            let keep: u32 = rolling_rule.as_ref().map(|r| r.keep).unwrap_or(5);

            let pattern_str = match compress {
                "compress" => format!("{}.{{}}.gz", location),
                _ => format!("{}.{{}}", location),
            };

            let roller = FixedWindowRoller::builder().build(pattern_str.as_str(), keep)?;
            let trigger = SizeTrigger::new(size_mb * 1024 * 1024);
            let policy = CompoundPolicy::new(Box::new(trigger), Box::new(roller));

            let file = RollingFileAppender::builder()
                .encoder(Box::new(JsonEncoder))
                .build(location, Box::new(policy)).unwrap();

            let config = Log4rsConfig::builder()
                .appender(Appender::builder().build("file", Box::new(file)))
                .build(Root::builder().appender("file").build(level_filter))?;

            log4rs::init_config(config).unwrap();

            info!(
                "Logging to: {}, Max file size: {}mb, Files to keep: {}, compression: {}",
                location, size_mb, keep, compress
            );
        } else {
            let stdout = ConsoleAppender::builder()
                .encoder(Box::new(JsonEncoder))
                .build();

            let config = Log4rsConfig::builder()
                .appender(Appender::builder().build("stdout", Box::new(stdout)))
                .build(Root::builder().appender("stdout").build(level_filter))?;

            log4rs::init_config(config).unwrap();

            info!("No files are configured, logging to stdout");
        }

        Ok(Self { access_log_level })
    }
}

fn create_logger_plugin(
    log_level: &str,
    file_location: Option<String>,
    access_level: &str,
    option: Option<noyalib::Value>,
) -> Result<Arc<dyn AccessLogger>, Box<dyn std::error::Error>> {
    let plugin = LoggerPlugin::initialize(
        log_level,
        file_location,
        access_level,
        option,
    )?;

    Ok(Arc::new(plugin))
}

impl AccessLogger for LoggerPlugin {
    fn pre_should_log(&self, response_code: u16) -> bool {
        match self.access_log_level {
            LogLevel::Access => true,
            LogLevel::None => false,
            LogLevel::Error => !(100..=399).contains(&response_code),
        }
    }

    fn format_access_log(&self, msg: &LogMessage) -> String {
        use chrono::Utc;
        let now = Utc::now().to_rfc3339();

        serde_json::json!({
            "timestamp": now,
            "response_code": msg.response_code,
            "summary": msg.summary,
            "client_ip": msg.client_ip.to_string(),
            "version": msg.version,
            "user_agent": msg.user_agent,
            "cache_status": msg.cache_status
        }).to_string()
    }
}

inventory::submit! {
    LoggerPluginEntry {
        create: create_logger_plugin,
    }
}
