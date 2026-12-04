---
title: "init(_:)"
path: /documentation/os/logger/init(_:)
url: https://developer.apple.com/documentation/os/logger/init(_:)
kind: init
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# init(_:)

*Initializer*

Creates a logger that writes to the specified log.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
init(_ logObj: OSLog)
```

## Parameters

- `logObj`: The log to write messages to.

## See Also

### Creating a Logger

- [`init()`](init().md) — Creates a logger that writes to the default subsystem.
- [`init(subsystem:category:)`](init(subsystem_category_)~08ff51.md) — Creates a logger using the specified subsystem and category.
- [`OSLog`](../oslog.md) — A container of related log messages.
