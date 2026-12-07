---
title: "CFRunLoopCopyCurrentMode(_:)"
path: /documentation/corefoundation/cfrunloopcopycurrentmode(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopcopycurrentmode(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopCopyCurrentMode(_:)

*Function*

Returns the name of the mode in which a given run loop is currently running.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopCopyCurrentMode(_ rl: CFRunLoop!) -> CFRunLoopMode!
```

## Parameters

- `rl`: The run loop to examine.

## Return Value

The mode in which `rl` is currently running; `NULL` if `rl` is not running. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

When run on the current thread’s run loop, the returned value identifies the run loop mode that made the callout in which your code is currently executing.

## See Also

### Managing Run Loop Modes

- [`CFRunLoopAddCommonMode(_:_:)`](cfrunloopaddcommonmode(____)~7e6ca8.md) — Adds a mode to the set of run loop common modes.
- [`CFRunLoopCopyAllModes(_:)`](cfrunloopcopyallmodes(__)~2fb6ca.md) — Returns an array that contains all the defined modes for a CFRunLoop object.
