---
title: "OS_LOG_TYPE_DEBUG"
path: /documentation/os/os_log_type_t/os_log_type_debug
url: https://developer.apple.com/documentation/os/os_log_type_t/os_log_type_debug
kind: case
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_LOG_TYPE_DEBUG

*Enumeration Case*

The debug log level.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
OS_LOG_TYPE_DEBUG
```

## Discussion

Logging a message of this type is equivalent to calling the [`os_log_debug`](../os_log_debug.md) function. Use this level to capture information that may be useful during development or while troubleshooting a specific problem.

Debug-level messages are only captured in memory when debug logging is enabled through a configuration change. They’re purged in accordance with the configuration’s persistence setting.
