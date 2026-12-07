---
title: "disabled"
path: /documentation/os/ossignposter/disabled
url: https://developer.apple.com/documentation/os/ossignposter/disabled
kind: property
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# disabled

*Type Property*

A shared signposter that doesn’t emit signposts at runtime.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
static var disabled: OSSignposter { get }
```

## Discussion

You can use the signposter this property returns to disable signposts in your production builds without having to refactor your code, as the following example demonstrates:

```swift
let signposter: OSSignposter
#if DEBUG
signposter = OSSignposter()
#else
signposter = OSSignposter.disabled
#endif
```

To determine if a signposter can emit signposts, use the [`isEnabled`](isenabled.md) property.

## See Also

### Creating a Signposter

- [`init()`](init().md) — Creates a signposter that uses the default subsystem.
- [`init(subsystem:category:)`](init(subsystem_category_)-94xpb~f3b0a5.md) — Creates a signposter that uses the specified subsystem and category.
- [`init(subsystem:category:)`](init(subsystem_category_)-4vdri~41fe04.md) — Creates a signposter that uses the specified subsystem and system-defined log category.
- [`init(logger:)`](init(logger_)~953f0e.md) — Creates a signposter that uses the subsystem and category of an existing logger.
- [`init(logHandle:)`](init(loghandle_)~caf3d3.md) — Creates a signposter that uses the subsystem and category of an existing log.
