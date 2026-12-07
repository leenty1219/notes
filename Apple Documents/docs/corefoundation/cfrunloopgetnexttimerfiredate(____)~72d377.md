---
title: "CFRunLoopGetNextTimerFireDate(_:_:)"
path: /documentation/corefoundation/cfrunloopgetnexttimerfiredate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopgetnexttimerfiredate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopGetNextTimerFireDate(_:_:)

*Function*

Returns the time at which the next timer will fire.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopGetNextTimerFireDate(_ rl: CFRunLoop!, _ mode: CFRunLoopMode!) -> CFAbsoluteTime
```

## Parameters

- `rl`: The run loop to examine.
- `mode`: The run loop mode within `rl` to test.

## Return Value

The earliest firing time of the run loop timers registered in `mode` for the run loop `rl`.

## See Also

### Managing Timers

- [`CFRunLoopAddTimer(_:_:_:)`](cfrunloopaddtimer(______)~08db86.md) — Adds a CFRunLoopTimer object to a run loop mode.
- [`CFRunLoopRemoveTimer(_:_:_:)`](cfrunloopremovetimer(______)~c24f37.md) — Removes a CFRunLoopTimer object from a run loop mode.
- [`CFRunLoopContainsTimer(_:_:_:)`](cfrunloopcontainstimer(______)~504266.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopTimer object.
