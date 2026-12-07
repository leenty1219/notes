---
title: "CFRunLoopRemoveTimer(_:_:_:)"
path: /documentation/corefoundation/cfrunloopremovetimer(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopremovetimer(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRemoveTimer(_:_:_:)

*Function*

Removes a CFRunLoopTimer object from a run loop mode.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopRemoveTimer(_ rl: CFRunLoop!, _ timer: CFRunLoopTimer!, _ mode: CFRunLoopMode!)
```

## Parameters

- `rl`: The run loop to modify.
- `timer`: The run loop timer to remove.
- `mode`: The run loop mode of `rl` from which to remove `timer`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to remove `timer` from the set of objects monitored by all the common modes.

## Discussion

If `rl` does not contain `timer` in `mode`, this function does nothing.

## See Also

### Managing Timers

- [`CFRunLoopAddTimer(_:_:_:)`](cfrunloopaddtimer(______)~08db86.md) — Adds a CFRunLoopTimer object to a run loop mode.
- [`CFRunLoopGetNextTimerFireDate(_:_:)`](cfrunloopgetnexttimerfiredate(____)~72d377.md) — Returns the time at which the next timer will fire.
- [`CFRunLoopContainsTimer(_:_:_:)`](cfrunloopcontainstimer(______)~504266.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopTimer object.
