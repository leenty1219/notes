---
title: "CFRunLoopContainsTimer(_:_:_:)"
path: /documentation/corefoundation/cfrunloopcontainstimer(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopcontainstimer(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopContainsTimer(_:_:_:)

*Function*

Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopTimer object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopContainsTimer(_ rl: CFRunLoop!, _ timer: CFRunLoopTimer!, _ mode: CFRunLoopMode!) -> Bool
```

## Parameters

- `rl`: The run loop to examine.
- `timer`: The run loop timer for which to search.
- `mode`: The run loop mode of `rl` in which to search for `timer`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to search for `timer` in the set of objects monitored by all the common modes.

## Return Value

`true` if `timer` is in mode `mode` of the run loop `rl`, `false` otherwise.

## Discussion

If `timer` was added to [`commonModes`](cfrunloopmode/commonmodes.md), this function returns `true` if `mode` is either [`commonModes`](cfrunloopmode/commonmodes.md) or any of the modes that has been added to the set of common modes.

## See Also

### Managing Timers

- [`CFRunLoopAddTimer(_:_:_:)`](cfrunloopaddtimer(______)~08db86.md) — Adds a CFRunLoopTimer object to a run loop mode.
- [`CFRunLoopGetNextTimerFireDate(_:_:)`](cfrunloopgetnexttimerfiredate(____)~72d377.md) — Returns the time at which the next timer will fire.
- [`CFRunLoopRemoveTimer(_:_:_:)`](cfrunloopremovetimer(______)~c24f37.md) — Removes a CFRunLoopTimer object from a run loop mode.
