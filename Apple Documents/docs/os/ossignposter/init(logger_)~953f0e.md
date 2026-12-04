---
title: "init(logger:)"
path: /documentation/os/ossignposter/init(logger:)
url: https://developer.apple.com/documentation/os/ossignposter/init(logger:)
kind: init
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# init(logger:)

*Initializer*

Creates a signposter that uses the subsystem and category of an existing logger.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
init(logger: Logger)
```

## Parameters

- `logger`: The logger that provides a subsystem and category for the signposter to use. For more information, see [`Logger`](../logger.md).

## See Also

### Creating a Signposter

- [`init()`](init().md) — Creates a signposter that uses the default subsystem.
- [`init(subsystem:category:)`](init(subsystem_category_)-94xpb~f3b0a5.md) — Creates a signposter that uses the specified subsystem and category.
- [`init(subsystem:category:)`](init(subsystem_category_)-4vdri~41fe04.md) — Creates a signposter that uses the specified subsystem and system-defined log category.
- [`init(logHandle:)`](init(loghandle_)~caf3d3.md) — Creates a signposter that uses the subsystem and category of an existing log.
- [`disabled`](disabled.md) — A shared signposter that doesn’t emit signposts at runtime.
