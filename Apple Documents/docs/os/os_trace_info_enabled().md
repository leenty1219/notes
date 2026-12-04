---
title: "os_trace_info_enabled()"
path: /documentation/os/os_trace_info_enabled()
url: https://developer.apple.com/documentation/os/os_trace_info_enabled()
kind: func
module: os
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# os_trace_info_enabled()

*Function*

Returns whether info level trace information is enabled.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
func os_trace_info_enabled() -> Bool
```

## Discussion

Generally, trace points should not involve expensive operations, however some circumstances warrant it. Use this function to do expensive work only when info level trace messages are enabled.

## See Also

### Deprecated Functions

- [`os_trace_debug_enabled()`](os_trace_debug_enabled().md) — Returns whether debug level trace information is enabled. *(deprecated)*
- [`os_trace_type_enabled(_:)`](os_trace_type_enabled(__)~545212.md) — Returns whether the specified info level trace information is enabled. *(deprecated)*
