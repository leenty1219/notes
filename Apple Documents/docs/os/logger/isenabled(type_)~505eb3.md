---
title: "isEnabled(type:)"
path: /documentation/os/logger/isenabled(type:)
url: https://developer.apple.com/documentation/os/logger/isenabled(type:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# isEnabled(type:)

*Instance Method*

Checks if the Logger can emit log messages for a given log type. This allows for more granular control over logging based on the log level.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
func isEnabled(type: OSLogType) -> Bool
```

## Parameters

- `type`: The log type to check (e.g., .default, .info, .debug, .error, .fault)

## Return Value

True if logging is enabled for the specified log type, false otherwise
