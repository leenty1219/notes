---
title: "NSUndoManagerWillRedoChange"
path: /documentation/foundation/nsnotification/name-swift.struct/nsundomanagerwillredochange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/nsundomanagerwillredochange
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSUndoManagerWillRedoChange

*Type Property*

Posted just before an undo manager performs a redo operation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let NSUndoManagerWillRedoChange: NSNotification.Name
```

## Discussion

The notification object is the [`UndoManager`](../../undomanager.md) object. This notification doesn’t contain a `userInfo` dictionary.

The system posts this notification on the actor, thread, or dispatch queue that calls [`redo()`](../../undomanager/redo().md).

## See Also

### Working with notifications

- [`NSUndoManagerWillUndoChange`](nsundomanagerwillundochange.md) — Posted just before an undo manager performs an undo operation.
- [`NSUndoManagerDidUndoChange`](nsundomanagerdidundochange.md) — Posted just after an undo manager performs an undo operation.
- [`NSUndoManagerDidRedoChange`](nsundomanagerdidredochange.md) — Posted just after an undo manager performs a redo operation.
- [`NSUndoManagerCheckpoint`](nsundomanagercheckpoint.md) — Posted whenever an undo manager opens or closes an undo group (except when it opens a top-level group) and when checking the redo stack.
- [`NSUndoManagerDidOpenUndoGroup`](nsundomanagerdidopenundogroup.md) — Posted whenever an undo manager opens an undo group.
- [`NSUndoManagerWillCloseUndoGroup`](nsundomanagerwillcloseundogroup.md) — Posted before an undo manager closes an undo group.
- [`NSUndoManagerDidCloseUndoGroup`](nsundomanagerdidcloseundogroup.md) — Posted after an undo manager closes an undo group.
- [`NSUndoManagerGroupIsDiscardableKey`](../../nsundomanagergroupisdiscardablekey.md) — A key, used in a notification’s user info, that indicates the undo group contains only discardable actions.
