---
title: "init(log:object:)"
path: /documentation/os/ossignpostid/init(log:object:)
url: https://developer.apple.com/documentation/os/ossignpostid/init(log:object:)
kind: init
module: os
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+"
---

# init(log:object:)

*Initializer*

Creates a signpost ID and associates it with the specified object.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 12.0+, macOS 10.14+, tvOS 12.0+, visionOS, watchOS 5.0+

```swift
init(log: OSLog, object: AnyObject)
```

## Parameters

- `log`: The log that you’re writing signposted events to.
- `object`: The object to associate with this signpost ID.

## Discussion

> **Important**
>
>  Don’t use this method if your signpost IDs cross process boundaries.

## See Also

### Creating a Signpost Identifier

- [`init(_:)`](init(__)~00a2b9.md) — Creates a signpost ID from an arbitrary 64-bit integer value.
- [`init(log:)`](init(log_)~4ec0e1.md) — Creates a signpost ID for the specified log. *(deprecated)*
