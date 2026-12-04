---
title: "os_log_debug_enabled"
path: /documentation/os/os_log_debug_enabled
url: https://developer.apple.com/documentation/os/os_log_debug_enabled
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# os_log_debug_enabled

*Macro*

Returns a Boolean value that indicates whether debug-level logging is in an enabled state for a specified log object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define os_log_debug_enabled(log)
```

## Parameters

- `log`: The [`OS_LOG_DEFAULT`](os_log_default.md) constant or a custom log object that you create with the [`os_log_create`](os_log_create.md) function.

## Return Value

[`true`](../swift/true.md) if debug-level logging is in an enabled state; otherwise, [`false`](../swift/false.md).

## See Also

### Related Documentation

- [`OS_LOG_TYPE_DEBUG`](../kernel/os_log_type_t/os_log_type_debug.md) — Debug-level messages are only captured in memory when debug logging is enabled through a configuration change. They're purged in accordance with the configuration's persistence setting. Messages logged at this level contain information t...

### Getting Log Configuration

- [`os_log_info_enabled`](os_log_info_enabled.md) — Returns a Boolean value that indicates whether info-level logging is in an enabled state for a specified log object.
- [`isEnabled(type:)`](oslog/isenabled(type_)~505eb3.md) — Returns a Boolean value that indicates whether the log can write messages with the specified log type.
- [`os_signpost_enabled`](os_signpost_enabled.md) — Returns a Boolean value that indicates whether signposts are in an enabled state for the specified log.
