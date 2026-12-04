---
title: "UndoManager.DidCloseUndoGroupMessage"
path: /documentation/foundation/undomanager/didcloseundogroupmessage
url: https://developer.apple.com/documentation/foundation/undomanager/didcloseundogroupmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# UndoManager.DidCloseUndoGroupMessage

*Structure*

A message that an undo manager sends after closing an undo group.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct DidCloseUndoGroupMessage
```

## Overview

The undo manager posts this message after you call [`endUndoGrouping()`](endundogrouping().md). Because this is a “did”-style message, the undo manager sends the message after it closes the undo group.

Observe this message with the identifier [`didCloseUndoGroup`](../notificationcenter/messageidentifier/didcloseundogroup.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`UndoManager`](../undomanager.md).

This message interoperates with the notification [`NSUndoManagerDidCloseUndoGroup`](../nsnotification/name-swift.struct/nsundomanagerdidcloseundogroup.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Initializers

- [`init(groupIsDiscardable:)`](didcloseundogroupmessage/init(groupisdiscardable_)~58d20d.md) — Creates a did close undo group message.

### Instance Properties

- [`groupIsDiscardable`](didcloseundogroupmessage/groupisdiscardable.md) — A Boolean value that indicates whether the undo group as a whole is discardable.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`UndoManager.WillUndoChangeMessage`](willundochangemessage.md) — A message that an undo manager sends before undoing a change.
- [`UndoManager.DidUndoChangeMessage`](didundochangemessage.md) — A message that an undo manager sends after undoing a change.
- [`UndoManager.WillRedoChangeMessage`](willredochangemessage.md) — A message that an undo manager sends before redoing a change.
- [`UndoManager.DidRedoChangeMessage`](didredochangemessage.md) — A message that an undo manager sends after redoing a change.
- [`UndoManager.CheckpointMessage`](checkpointmessage.md) — A message that an undo manager sends at certain checkpoints.
- [`UndoManager.DidOpenUndoGroupMessage`](didopenundogroupmessage.md) — A message that an undo manager sends after opening an undo group.
- [`UndoManager.WillCloseUndoGroupMessage`](willcloseundogroupmessage.md) — A message that an undo manager sends before closing an undo group.
