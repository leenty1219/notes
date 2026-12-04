---
title: "init(log:)"
path: /documentation/os/ossignpostid/init(log:)
url: https://developer.apple.com/documentation/os/ossignpostid/init(log:)
kind: init
module: os
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# init(log:)

*Initializer*

Creates a signpost ID for the specified log.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
init(log: OSLog)
```

## Parameters

- `log`: The log that you’re writing signposted events to.

## See Also

### Creating a Signpost Identifier

- [`init(_:)`](init(__)~00a2b9.md) — Creates a signpost ID from an arbitrary 64-bit integer value.
- [`init(log:object:)`](init(log_object_)~62526d.md) — Creates a signpost ID and associates it with the specified object. *(deprecated)*
