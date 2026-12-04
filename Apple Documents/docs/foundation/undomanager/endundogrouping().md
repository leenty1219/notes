---
title: "endUndoGrouping()"
path: /documentation/foundation/undomanager/endundogrouping()
url: https://developer.apple.com/documentation/foundation/undomanager/endundogrouping()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# endUndoGrouping()

*Instance Method*

Marks the end of an undo group.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func endUndoGrouping()
```

## Discussion

All individual undo operations back to the matching [`beginUndoGrouping()`](beginundogrouping().md) message are grouped together and reversed by a later [`undo()`](undo().md) or [`undoNestedGroup()`](undonestedgroup().md) message. Undo groups can be nested, thus providing functionality similar to nested transactions. Raises an `NSInternalInconsistencyException` if there’s no [`beginUndoGrouping()`](beginundogrouping().md) message in effect.

This method posts an [`NSUndoManagerCheckpoint`](../nsnotification/name-swift.struct/nsundomanagercheckpoint.md) and an [`NSUndoManagerDidCloseUndoGroup`](../nsnotification/name-swift.struct/nsundomanagerdidcloseundogroup.md) just before the group is closed.

## See Also

### Related Documentation

- [`levelsOfUndo`](levelsofundo.md) — The maximum number of top-level undo groups the undo manager holds.

### Creating undo groups

- [`beginUndoGrouping()`](beginundogrouping().md) — Marks the beginning of an undo group.
- [`groupsByEvent`](groupsbyevent.md) — A Boolean value that indicates whether the manager automatically creates undo groups around each pass of the run loop.
- [`groupingLevel`](groupinglevel.md) — The number of nested undo groups (or redo groups, if redo is the most recent operation) in the current event loop.
