---
title: "didCloseUndoGroup"
path: /documentation/foundation/notificationcenter/messageidentifier/didcloseundogroup
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/didcloseundogroup
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# didCloseUndoGroup

*Type Property*

An identifier for a message about an undo manager having closed an undo group.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var didCloseUndoGroup: NotificationCenter.BaseMessageIdentifier<UndoManager.DidCloseUndoGroupMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`UndoManager.DidCloseUndoGroupMessage`](../../undomanager/didcloseundogroupmessage.md).

## See Also

### Identifying undo manager messages

- [`willUndoChange`](willundochange.md) — An identifier for a message about an undo manager preparing to perform an undo.
- [`didUndoChange`](didundochange.md) — An identifier for a message about an undo manager having performed an undo.
- [`willRedoChange`](willredochange.md) — An identifier for a message about an undo manager preparing to perform a redo.
- [`didRedoChange`](didredochange.md) — An identifier for a message about an undo manager having performed a redo.
- [`checkpoint`](checkpoint.md) — An identifier for a message about an undo manager reaching a checkpoint.
- [`didOpenUndoGroup`](didopenundogroup.md) — An identifier for a message about an undo manager having opened an undo group.
- [`willCloseUndoGroup`](willcloseundogroup.md) — An identifier for a message about an undo manager preparing to close an undo group.
