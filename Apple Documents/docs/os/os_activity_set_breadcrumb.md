---
title: "os_activity_set_breadcrumb"
path: /documentation/os/os_activity_set_breadcrumb
url: https://developer.apple.com/documentation/os/os_activity_set_breadcrumb
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# os_activity_set_breadcrumb

*Macro*

Flags the current activity as a breadcrumb, to signify an interesting event.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define os_activity_set_breadcrumb(name)
```

## Parameters

- `name`: A label that describes the breadcrumb.

## Discussion

Use breadcrumbs to track interactions that span across multiple activities. Keep in mind that not all activities are interesting events.

This function can only be called once per activity;  subsequent calls are ignored.

## See Also

### Deprecated Macros

- [`os_activity_start`](os_activity_start.md) *(deprecated)*
- [`OS_TRACE_TYPE_DEBUG`](os_trace_type_debug.md) — Trace messages that occur when a debugger is attached. *(deprecated)*
- [`OS_TRACE_TYPE_INFO`](os_trace_type_info.md) — Trace messages that occur when a debugger is attached and additional info is requested. *(deprecated)*
- [`OS_TRACE_TYPE_RELEASE`](os_trace_type_release.md) — Trace messages to be captured on your app when instealled on a user’s device. *(deprecated)*
