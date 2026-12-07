---
title: "CKSyncEngine.Event.StateUpdate"
path: /documentation/cloudkit/cksyncengine-5sie5/event/stateupdate
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/stateupdate
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.StateUpdate

*Structure*

The sync engine state was updated, and you should persist it locally.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct StateUpdate
```

## Overview

In order to function properly and efficiently, [`CKSyncEngine`](../../cksyncengine-5sie5.md) tracks some state internally. When the sync engine state changes, it gives you the latest serialized version in a [`CKSyncEngine.Event.StateUpdate`](stateupdate.md) event. This event happens occasionally when the sync engine modifies the state internally during normal sync operation. This event also happens when you change the state yourself.

The sync engine does not persist this state to disk, so you need to persist it alongside your own local data. The next time your process launches, use this latest state serialization in [`stateSerialization`](../configuration/stateserialization.md) to initialize your sync engine.

This state is directly tied to the changes you fetch and send with the sync engine. You should persist this state alongside any changes fetched prior to receiving this state.

## Topics

### Accessing the state

- [`stateSerialization`](stateupdate/stateserialization.md) — The current state of the sync engine.

### Debugging the event

- [`description`](stateupdate/description.md) — A textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](stateupdate/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### State updates

- [`CKSyncEngine.Event.stateUpdate(_:)`](stateupdate(__)~1624b3.md) — The sync engine updated its state.
