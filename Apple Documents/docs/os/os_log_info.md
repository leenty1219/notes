---
title: "os_log_info"
path: /documentation/os/os_log_info
url: https://developer.apple.com/documentation/os/os_log_info
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# os_log_info

*Macro*

Sends an info-level message to the logging system.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define os_log_info(log, format, ...)
```

## Parameters

- `log`: The [`OS_LOG_DEFAULT`](os_log_default.md) constant or a custom log object previously created by the [`os_log_create`](os_log_create.md) function.
- `format`: A constant string or format string that produces a human-readable log message. See [String Format Specifiers](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/formatSpecifiers.html#//apple_ref/doc/uid/TP40004265).

## Discussion

Calling this function is equivalent to calling the [`os_log_with_type`](os_log_with_type.md) function and specifying a log type of [`OS_LOG_TYPE_INFO`](os_log_type_t/os_log_type_info.md).

## See Also

### Related Documentation

- [`OS_LOG_TYPE_INFO`](../kernel/os_log_type_t/os_log_type_info.md) — Info-level messages are initially stored in memory buffers. Without a configuration change, they are not moved to the data store and are purged as memory buffers fill. They are, however, captured in the data store when faults and, option...

### Log Messages

- [Message Argument Formatters](message-argument-formatters.md) — Manage the privacy and presentation of the message’s interpolated values using type-aware formatters.
- [Legacy Logging Symbols](legacy-logging-symbols.md) — Migrate your code away from using these legacy symbols.
- [os_log_t](os-log-t.md) — A log object that you pass to logging functions to send messages to that log.
- [`os_log_with_type`](os_log_with_type.md) — Sends a message at a specific logging level, such as default, info, debug, error, or fault, to the logging system.
- [`OSLogType`](oslogtype.md) — The various log levels that the unified logging system provides.
- [`os_log`](os_log.md) — Sends a default-level message to the logging system.
- [`os_log_debug`](os_log_debug.md) — Sends a debug-level message to the logging system.
- [`os_log_error`](os_log_error.md) — Sends an error-level message to the logging system.
- [`os_log_fault`](os_log_fault.md) — Sends a fault-level message to the logging system.
