---
title: "CFRunLoopAddSource(_:_:_:)"
path: /documentation/corefoundation/cfrunloopaddsource(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopaddsource(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopAddSource(_:_:_:)

*Function*

Adds a CFRunLoopSource object to a run loop mode.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopAddSource(_ rl: CFRunLoop!, _ source: CFRunLoopSource!, _ mode: CFRunLoopMode!)
```

## Parameters

- `rl`: The run loop to modify.
- `source`: The run loop source to add. The source is retained by the run loop.
- `mode`: The run loop mode to which to add `source`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to add `source` to the set of objects monitored by all the common modes.

## Discussion

If `source` is a version 0 source, this function calls the `schedule` callback function specified in the context structure for `source`. See [`CFRunLoopSourceContext`](cfrunloopsourcecontext.md) for more details.

A run loop source can be registered in multiple run loops and run loop modes at the same time. When the source is signaled, whichever run loop that happens to detect the signal first will fire the source.

If `rl` already contains `source` in `mode`, this function does nothing.

## See Also

### Managing Sources

- [`CFRunLoopContainsSource(_:_:_:)`](cfrunloopcontainssource(______)~db99a5.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopSource object.
- [`CFRunLoopRemoveSource(_:_:_:)`](cfrunloopremovesource(______)~0737ec.md) — Removes a CFRunLoopSource object from a run loop mode.
