---
title: "NSUndoCloseGroupingRunLoopOrdering"
path: /documentation/foundation/nsundoclosegroupingrunloopordering
url: https://developer.apple.com/documentation/foundation/nsundoclosegroupingrunloopordering
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUndoCloseGroupingRunLoopOrdering

*Global Variable*

A priority to use when using a run loop to close an undo group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSUndoCloseGroupingRunLoopOrdering: Int { get }
```

## Discussion

Use this value as the `order` parameter if you call [`perform(_:target:argument:order:modes:)`](runloop/perform(__target_argument_order_modes_)~2af6ac.md) to have a [`RunLoop`](runloop.md) perform a selector that closes an undo group.

## See Also

### Working with run loops

- [`runLoopModes`](undomanager/runloopmodes.md) — The modes governing the types of input to handle during a cycle of the run loop.
