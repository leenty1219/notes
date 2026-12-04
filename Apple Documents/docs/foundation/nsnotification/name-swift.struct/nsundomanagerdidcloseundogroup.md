---
title: "NSUndoManagerDidCloseUndoGroup"
path: /documentation/foundation/nsnotification/name-swift.struct/nsundomanagerdidcloseundogroup
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsundomanagerdidcloseundogroup
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUndoManagerDidCloseUndoGroup

*Type Property*

Posted after an undo manager closes an undo group.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let NSUndoManagerDidCloseUndoGroup: NSNotification.Name
```

## Discussion

This notification originates in the implementation of the [`endUndoGrouping()`](../../undomanager/endundogrouping().md) method.

The notification object is the `NSUndoManager` object. This notification doesn’t contain a `userInfo` dictionary.

The system posts this notification on the actor, thread, or dispatch queue that calls [`endUndoGrouping()`](../../undomanager/endundogrouping().md).

## See Also

### Working with notifications

- [`NSUndoManagerWillUndoChange`](nsundomanagerwillundochange.md) — Posted just before an undo manager performs an undo operation.
- [`NSUndoManagerDidUndoChange`](nsundomanagerdidundochange.md) — Posted just after an undo manager performs an undo operation.
- [`NSUndoManagerWillRedoChange`](nsundomanagerwillredochange.md) — Posted just before an undo manager performs a redo operation.
- [`NSUndoManagerDidRedoChange`](nsundomanagerdidredochange.md) — Posted just after an undo manager performs a redo operation.
- [`NSUndoManagerCheckpoint`](nsundomanagercheckpoint.md) — Posted whenever an undo manager opens or closes an undo group (except when it opens a top-level group) and when checking the redo stack.
- [`NSUndoManagerDidOpenUndoGroup`](nsundomanagerdidopenundogroup.md) — Posted whenever an undo manager opens an undo group.
- [`NSUndoManagerWillCloseUndoGroup`](nsundomanagerwillcloseundogroup.md) — Posted before an undo manager closes an undo group.
- [`NSUndoManagerGroupIsDiscardableKey`](../../nsundomanagergroupisdiscardablekey.md) — A key, used in a notification’s user info, that indicates the undo group contains only discardable actions.
