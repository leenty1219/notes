---
title: "CFRunLoopRemoveSource(_:_:_:)"
path: /documentation/corefoundation/cfrunloopremovesource(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopremovesource(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRemoveSource(_:_:_:)

*Function*

Removes a CFRunLoopSource object from a run loop mode.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopRemoveSource(_ rl: CFRunLoop!, _ source: CFRunLoopSource!, _ mode: CFRunLoopMode!)
```

## Parameters

- `rl`: The run loop to modify.
- `source`: The run loop source to remove.
- `mode`: The run loop mode of `rl` from which to remove `source`. Use the constant [`commonModes`](cfrunloopmode/commonmodes.md) to remove `source` from the set of objects monitored by all the common modes.

## Discussion

If `source` is a version 0 source, this function calls the `cancel` callback function specified in the context structure for `source`. See [`CFRunLoopSourceContext`](cfrunloopsourcecontext.md) and [`CFRunLoopSourceContext1`](cfrunloopsourcecontext1.md)for more details.

If `rl` does not contain `source` in `mode`, this function does nothing.

## See Also

### Managing Sources

- [`CFRunLoopAddSource(_:_:_:)`](cfrunloopaddsource(______)~59c1ff.md) — Adds a CFRunLoopSource object to a run loop mode.
- [`CFRunLoopContainsSource(_:_:_:)`](cfrunloopcontainssource(______)~db99a5.md) — Returns a Boolean value that indicates whether a run loop mode contains a particular CFRunLoopSource object.
