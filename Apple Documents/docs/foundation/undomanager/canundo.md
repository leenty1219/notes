---
title: "canUndo"
path: /documentation/foundation/undomanager/canundo
url: https://developer.apple.com/documentation/foundation/undomanager/canundo
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# canUndo

*Instance Property*

A Boolean value that indicates whether the manager has any actions to undo.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var canUndo: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the manager has any actions to undo, otherwise [`false`](../../swift/false.md).

The return value doesn’t mean you can safely invoke [`undo()`](undo().md) or [`undoNestedGroup()`](undonestedgroup().md)—you may have to close open undo groups first.

## See Also

### Related Documentation

- [`registerUndo(withTarget:selector:object:)`](registerundo(withtarget_selector_object_)~eeb6a1.md) — Registers the selector of the specified target to implement a single undo operation that the target receives.
- [`enableUndoRegistration()`](enableundoregistration().md) — Enables the recording of undo operations.

### Checking undo ability

- [`canRedo`](canredo.md) — A Boolean value that indicates whether the manager has any actions to redo.
