---
title: "CFRunLoopRemoveObserver(_:_:_:)"
path: /documentation/corefoundation/cfrunloopremoveobserver(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopremoveobserver(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRemoveObserver(_:_:_:)

*Function*

Removes a CFRunLoopObserver object from a run loop mode.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopRemoveObserver(_ rl: CFRunLoop!, _ observer: CFRunLoopObserver!, _ mode: CFRunLoopMode!)
```

## Parameters

- `rl`: The run loop to modify.
- `observer`: The run loop observer to remove.
- `mode`: The run loop mode of `rl` from which to remove `observer`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to remove `observer` from the set of objects monitored by all the common modes.

## Discussion

If `rl` does not contain `observer` in `mode`, this function does nothing.

## See Also

### Managing Observers

- [`CFRunLoopAddObserver(_:_:_:)`](cfrunloopaddobserver(______)~c001bd.md) — Adds a CFRunLoopObserver object to a run loop mode.
- [`CFRunLoopContainsObserver(_:_:_:)`](cfrunloopcontainsobserver(______)~150741.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopObserver object.
