---
title: "CFRunLoopContainsSource(_:_:_:)"
path: /documentation/corefoundation/cfrunloopcontainssource(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopcontainssource(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopContainsSource(_:_:_:)

*Function*

Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopSource object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopContainsSource(_ rl: CFRunLoop!, _ source: CFRunLoopSource!, _ mode: CFRunLoopMode!) -> Bool
```

## Parameters

- `rl`: The run loop to examine.
- `source`: The run loop source for which to search.
- `mode`: The run loop mode of `rl` in which to search. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to search for `source` in the set of objects monitored by all the common modes.

## Return Value

`true` if `source` is in mode `mode` of the run loop `rl`, otherwise `false`.

## Discussion

If `source` was added to [`commonModes`](cfrunloopmode/commonmodes.md), this function returns `true` if `mode` is either [`commonModes`](cfrunloopmode/commonmodes.md) or any of the modes that has been added to the set of common modes.

## See Also

### Managing Sources

- [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md) — Adds a CFRunLoopSource object to a run loop mode.
- [`CFRunLoopRemoveSource(_:_:_:)`](cfrunloopremovesource(______)~0737ec.md) — Removes a CFRunLoopSource object from a run loop mode.
