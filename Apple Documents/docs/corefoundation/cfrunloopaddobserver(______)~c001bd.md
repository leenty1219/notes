---
title: "CFRunLoopAddObserver(_:_:_:)"
path: /documentation/corefoundation/cfrunloopaddobserver(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopaddobserver(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopAddObserver(_:_:_:)

*Function*

Adds a CFRunLoopObserver object to a run loop mode.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopAddObserver(_ rl: CFRunLoop!, _ observer: CFRunLoopObserver!, _ mode: CFRunLoopMode!)
```

## Parameters

- `rl`: The run loop to modify.
- `observer`: The run loop observer to add.
- `mode`: The run loop mode to which to add `observer`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to add `observer` to the set of objects monitored by all the common modes.

## Discussion

A run loop observer can be registered in only one run loop at a time, although it can be added to multiple run loop modes within that run loop.

If `rl` already contains `observer` in `mode`, this function does nothing.

## See Also

### Managing Observers

- [`CFRunLoopContainsObserver(_:_:_:)`](cfrunloopcontainsobserver(______)~150741.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopObserver object.
- [`CFRunLoopRemoveObserver(_:_:_:)`](cfrunloopremoveobserver(______)~01174e.md) — Removes a CFRunLoopObserver object from a run loop mode.
