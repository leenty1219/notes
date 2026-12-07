---
title: "os_activity_end"
path: /documentation/os/os_activity_end
url: https://developer.apple.com/documentation/os/os_activity_end
kind: func
module: os
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# os_activity_end

*Function*

Ends the specified activity on the current thread.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```occ
extern void os_activity_end(os_activity_t activity);
```

## Parameters

- `activity`: The activity to end.

## Discussion

Calling this function signifies only that the originator has received control back from the activity.  Work related to the activity may still be in flight at the time this function is called.

## See Also

### Deprecated Functions

- [`os_log_is_enabled`](os_log_is_enabled.md) *(deprecated)*
- [`os_log_is_debug_enabled`](os_log_is_debug_enabled.md) *(deprecated)*
- [`os_activity_get_active`](os_activity_get_active.md) — Returns the stack of nested activities associated with the current thread. *(deprecated)*
- [`os_trace_debug_enabled()`](os_trace_debug_enabled().md) — Returns whether debug level trace information is enabled. *(deprecated)*
- [`os_trace_info_enabled()`](os_trace_info_enabled().md) — Returns whether info level trace information is enabled. *(deprecated)*
- [`os_trace_type_enabled(_:)`](os_trace_type_enabled(__)~545212.md) — Returns whether the specified info level trace information is enabled. *(deprecated)*
