---
title: "init(subsystem:category:)"
path: /documentation/os/ossignposter/init(subsystem:category:)-4vdri
url: https://developer.apple.com/documentation/os/ossignposter/init(subsystem:category:)-4vdri
kind: init
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# init(subsystem:category:)

*Initializer*

Creates a signposter that uses the specified subsystem and system-defined log category.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
init(subsystem: String, category: OSLog.Category)
```

## Parameters

- `subsystem`: The string that identifies the subsystem that emits signposts. Typically, you use the same value as your app’s *bundle ID*. For more information, see [`CFBundleIdentifier`](../../bundleresources/information-property-list/cfbundleidentifier.md).
- `category`: The system-defined category, which the system uses to categorize emitted signposts. For possible values, see [`OSLog.Category`](../oslog/category.md).

## See Also

### Creating a Signposter

- [`init()`](init().md) — Creates a signposter that uses the default subsystem.
- [`init(subsystem:category:)`](init(subsystem_category_)-94xpb~f3b0a5.md) — Creates a signposter that uses the specified subsystem and category.
- [`init(logger:)`](init(logger_)~953f0e.md) — Creates a signposter that uses the subsystem and category of an existing logger.
- [`init(logHandle:)`](init(loghandle_)~caf3d3.md) — Creates a signposter that uses the subsystem and category of an existing log.
- [`disabled`](disabled.md) — A shared signposter that doesn’t emit signposts at runtime.
