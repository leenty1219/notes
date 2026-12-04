---
title: "init(_:)"
path: /documentation/os/ossignpostid/init(_:)
url: https://developer.apple.com/documentation/os/ossignpostid/init(_:)
kind: init
module: os
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# init(_:)

*Initializer*

Creates a signpost ID from an arbitrary 64-bit integer value.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
init(_ value: UInt64)
```

## Parameters

- `value`: The value to use when generating the signpost ID.

## See Also

### Creating a Signpost Identifier

- [`init(log:)`](init(log_)~4ec0e1.md) — Creates a signpost ID for the specified log. *(deprecated)*
- [`init(log:object:)`](init(log_object_)~62526d.md) — Creates a signpost ID and associates it with the specified object. *(deprecated)*
