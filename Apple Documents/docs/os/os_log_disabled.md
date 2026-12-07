---
title: "OS_LOG_DISABLED"
path: /documentation/os/os_log_disabled
url: https://developer.apple.com/documentation/os/os_log_disabled
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_LOG_DISABLED

*Macro*

The shared disabled log.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define OS_LOG_DISABLED
```

## Discussion

Passing this constant to an `os_log` function, such as `os_log`, `os_log_info`, `os_log_debug`, `os_log_error`, or `os_log_fault`, prevents the system from logging a message.

## See Also

### Getting the Standard Log Objects

- [`OS_LOG_DEFAULT`](os_log_default.md) — The shared default log.
