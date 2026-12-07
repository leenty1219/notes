---
title: "CFRunLoopCopyAllModes(_:)"
path: /documentation/corefoundation/cfrunloopcopyallmodes(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopcopyallmodes(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopCopyAllModes(_:)

*Function*

Returns an array that contains all the defined modes for a CFRunLoop object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopCopyAllModes(_ rl: CFRunLoop!) -> CFArray!
```

## Parameters

- `rl`: The run loop to examine.

## Return Value

An array that contains all the run loop modes defined for `rl`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Managing Run Loop Modes

- [`CFRunLoopAddCommonMode(_:_:)`](cfrunloopaddcommonmode(____)~7e6ca8.md) — Adds a mode to the set of run loop common modes.
- [`CFRunLoopCopyCurrentMode(_:)`](cfrunloopcopycurrentmode(__)~01a35a.md) — Returns the name of the mode in which a given run loop is currently running.
