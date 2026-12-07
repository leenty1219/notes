---
title: "os_trace_debug_enabled()"
path: /documentation/os/os_trace_debug_enabled()
url: https://developer.apple.com/documentation/os/os_trace_debug_enabled()
kind: func
module: os
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 8.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# os_trace_debug_enabled()

*Function*

Returns whether debug level trace information is enabled.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 8.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
func os_trace_debug_enabled() -> Bool
```

## Discussion

Generally, trace points should not involve expensive operations, however some circumstances warrant it.  Use this function to do expensive work only when debug level trace messages are enabled.

## See Also

### Deprecated Functions

- [`os_trace_info_enabled()`](os_trace_info_enabled().md) — Returns whether info level trace information is enabled. *(deprecated)*
- [`os_trace_type_enabled(_:)`](os_trace_type_enabled(__)~545212.md) — Returns whether the specified info level trace information is enabled. *(deprecated)*
