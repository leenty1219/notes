---
title: "disabled"
path: /documentation/os/oslog/disabled
url: https://developer.apple.com/documentation/os/oslog/disabled
kind: property
module: os
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# disabled

*Type Property*

The shared disabled log.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
static let disabled: OSLog
```

## Discussion

Passing this constant to an `os_log` function prevents the system from logging a message.

## See Also

### Getting the Shared Logs

- [`default`](default.md) — The shared default log.
