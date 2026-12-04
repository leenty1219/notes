---
title: "emitEvent(_:id:)"
path: /documentation/os/ossignposter/emitevent(_:id:)
url: https://developer.apple.com/documentation/os/ossignposter/emitevent(_:id:)
kind: method
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# emitEvent(_:id:)

*Instance Method*

Marks a point of interest in time.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func emitEvent(_ name: StaticString, id: OSSignpostID = .exclusive)
```

## Parameters

- `name`: The event’s name.
- `id`: The event’s identifier. The default value is [`exclusive`](../ossignpostid/exclusive.md).

## Mentioned in

- [Recording Performance Data](../recording-performance-data.md)

## Discussion

You can use the [`makeSignpostID()`](makesignpostid().md) and [`makeSignpostID(from:)`](makesignpostid(from_)~ef99e6.md) methods to generate an identifier for the event, as the following example shows:

```swift
// Create a signposter using the default subsystem.
let signposter = OSSignposter()
        
// Generate a signpost ID to associate with the event.
let signpostID = signposter.makeSignpostID()
        
// Emit a named event using the signpost ID.
signposter.emitEvent("Example Event", id: signpostID)
```

## See Also

### Emitting Individual Signposts

- [`emitEvent(_:id:_:)`](emitevent(__id___)~755cee.md) — Marks a point of interest in time and attaches the specified message.
