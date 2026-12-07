---
title: "os_activity_get_active"
path: /documentation/os/os_activity_get_active
url: https://developer.apple.com/documentation/os/os_activity_get_active
kind: func
module: os
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# os_activity_get_active

*Function*

Returns the stack of nested activities associated with the current thread.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```occ
extern unsigned int os_activity_get_active(os_activity_id_t *entries, unsigned int *count);
```

## Parameters

- `entries`: A buffer sized to hold the the number of activities being requested.
- `count`: The number of activities requested.

## Return Value

The number of activities written to `entries`.

## Discussion

Because activities can be nested, there can be more than one activity involved on the current thread.

This function should be used only by diagnostic tools for making additional determinations about a situation.

## See Also

### Deprecated Functions

- [`os_log_is_enabled`](os_log_is_enabled.md) *(deprecated)*
- [`os_log_is_debug_enabled`](os_log_is_debug_enabled.md) *(deprecated)*
- [`os_activity_end`](os_activity_end.md) — Ends the specified activity on the current thread. *(deprecated)*
- [`os_trace_debug_enabled()`](os_trace_debug_enabled().md) — Returns whether debug level trace information is enabled. *(deprecated)*
- [`os_trace_info_enabled()`](os_trace_info_enabled().md) — Returns whether info level trace information is enabled. *(deprecated)*
- [`os_trace_type_enabled(_:)`](os_trace_type_enabled(__)~545212.md) — Returns whether the specified info level trace information is enabled. *(deprecated)*
