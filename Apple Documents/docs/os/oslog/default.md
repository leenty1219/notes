---
title: "default"
path: /documentation/os/oslog/default
url: https://developer.apple.com/documentation/os/oslog/default
kind: property
module: os
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# default

*Type Property*

The shared default log.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
static let `default`: OSLog
```

## Discussion

Passing this constant to an `os_log` function causes the system to log a message with the system’s standard behavior.

## See Also

### Getting the Shared Logs

- [`disabled`](disabled.md) — The shared disabled log.
