---
title: "undoActionIsDiscardable"
path: /documentation/foundation/undomanager/undoactionisdiscardable
url: https://developer.apple.com/documentation/foundation/undomanager/undoactionisdiscardable
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# undoActionIsDiscardable

*Instance Property*

A Boolean value that indicates whether the next undo action is discardable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var undoActionIsDiscardable: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the action is discardable; [`false`](../../swift/false.md) otherwise.

Specifies that the latest undo action may be safely discarded when a document can not be saved for any reason. These are typically actions that don’t affect persistent state.

An example might be an undo action that changes the viewable area of a document.

## See Also

### Using discardable undo and redo actions

- [`setActionIsDiscardable(_:)`](setactionisdiscardable(__)~93c963.md) — Sets whether the next undo or redo action is discardable.
- [`redoActionIsDiscardable`](redoactionisdiscardable.md) — A Boolean value that indicates whether the next redo action is discardable.
