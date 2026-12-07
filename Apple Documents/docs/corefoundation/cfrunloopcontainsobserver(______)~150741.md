---
title: "CFRunLoopContainsObserver(_:_:_:)"
path: /documentation/corefoundation/cfrunloopcontainsobserver(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopcontainsobserver(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopContainsObserver(_:_:_:)

*Function*

Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopObserver object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopContainsObserver(_ rl: CFRunLoop!, _ observer: CFRunLoopObserver!, _ mode: CFRunLoopMode!) -> Bool
```

## Parameters

- `rl`: The run loop to examine.
- `observer`: The run loop observer for which to search.
- `mode`: The run loop mode in which to search for `observer`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to search for `observer` in the set of objects monitored by all the common modes.

## Return Value

`true` if `observer` is in mode `mode` of the run loop `rl`, otherwise `false`.

## Discussion

If `observer` was added to [`commonModes`](cfrunloopmode/commonmodes.md), this function returns `true` if `mode` is either [`commonModes`](cfrunloopmode/commonmodes.md) or any of the modes that has been added to the set of common modes.

## See Also

### Managing Observers

- [`CFRunLoopAddObserver(_:_:_:)`](cfrunloopaddobserver(______)~c001bd.md) — Adds a CFRunLoopObserver object to a run loop mode.
- [`CFRunLoopRemoveObserver(_:_:_:)`](cfrunloopremoveobserver(______)~01174e.md) — Removes a CFRunLoopObserver object from a run loop mode.
