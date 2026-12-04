---
title: "CKSyncEngine.Event"
path: /documentation/cloudkit/cksyncengine-5sie5/event
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event

*Enumeration*

Describes an event that occurs during a sync operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum Event
```

## Overview

While syncing, [`CKSyncEngine`](../cksyncengine-5sie5.md) posts several different types of events. Each event has an associated struct value with details describing the nature of the event.

See the documentation for each event struct for more details about when and why an event is posted.

> **Important**
>
> You don’t create instances of this type manually. Instead, the sync engine provides them to your app’s delegate during sync operations.

## Topics

### Account changes

- [`CKSyncEngine.Event.accountChange(_:)`](event/accountchange(__)~ab7a53.md) — The user signed in or out of their account.
- [`CKSyncEngine.Event.AccountChange`](event/accountchange.md) — The user signed in or out of their account.

### Remote database changes

- [`CKSyncEngine.Event.willFetchChanges(_:)`](event/willfetchchanges(__)~1c5e87.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.WillFetchChanges`](event/willfetchchanges.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.fetchedDatabaseChanges(_:)`](event/fetcheddatabasechanges(__)~f4fde7.md) — The sync engine has fetched new database changes from the server.
- [`CKSyncEngine.Event.FetchedDatabaseChanges`](event/fetcheddatabasechanges.md) — A type that provides information about fetched database changes.
- [`CKSyncEngine.Event.didFetchChanges(_:)`](event/didfetchchanges(__)~b9be00.md) — The sync engine finished fetching changes from the server.
- [`CKSyncEngine.Event.DidFetchChanges`](event/didfetchchanges.md) — A type that provides information about a finished database fetch.

### Remote record zone changes

- [`CKSyncEngine.Event.willFetchRecordZoneChanges(_:)`](event/willfetchrecordzonechanges(__)~8268b7.md) — The sync engine is about to fetch record zone changes from the server for a specific zone.
- [`CKSyncEngine.Event.WillFetchRecordZoneChanges`](event/willfetchrecordzonechanges.md) — A type that provides information about an imminent fetch of changes in a record zone.
- [`CKSyncEngine.Event.fetchedRecordZoneChanges(_:)`](event/fetchedrecordzonechanges(__)~74ee7f.md) — The sync engine fetched new record zone changes from the server.
- [`CKSyncEngine.Event.FetchedRecordZoneChanges`](event/fetchedrecordzonechanges.md) — A type that provides information about fetched record zone changes.
- [`CKSyncEngine.Event.didFetchRecordZoneChanges(_:)`](event/didfetchrecordzonechanges(__)~2f4c8b.md) — The sync engine has completed fetching record zone changes from the server for a specific zone.
- [`CKSyncEngine.Event.DidFetchRecordZoneChanges`](event/didfetchrecordzonechanges.md) — A type that provides information about a finished record zone fetch.

### Pending local changes

- [`CKSyncEngine.Event.willSendChanges(_:)`](event/willsendchanges(__)~d24212.md) — The sync engine is about to send changes to the server.
- [`CKSyncEngine.Event.WillSendChanges`](event/willsendchanges.md) — A type that provides information about an imminent send of local changes.
- [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](event/sentdatabasechanges(__)~ef1e8b.md) — The sync engine sent a batch of database changes to the server.
- [`CKSyncEngine.Event.SentDatabaseChanges`](event/sentdatabasechanges.md) — A type that provides information about a sent batch of database changes.
- [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](event/sentrecordzonechanges(__)~b7e09f.md) — The sync engine sent a batch of record zone changes to the server.
- [`CKSyncEngine.Event.SentRecordZoneChanges`](event/sentrecordzonechanges.md) — The sync engine finished sending a batch of record zone changes to the server.
- [`CKSyncEngine.Event.didSendChanges(_:)`](event/didsendchanges(__)~db16cb.md) — The sync engine finished sending changes to the server.
- [`CKSyncEngine.Event.DidSendChanges`](event/didsendchanges.md) — A type that provides information about a finished send operation.

### State updates

- [`CKSyncEngine.Event.stateUpdate(_:)`](event/stateupdate(__)~1624b3.md) — The sync engine updated its state.
- [`CKSyncEngine.Event.StateUpdate`](event/stateupdate.md) — The sync engine state was updated, and you should persist it locally.

### Debugging the event

- [`description`](event/description.md) — A textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](event/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling sync events

- [`handleEvent(_:syncEngine:)`](../cksyncenginedelegate-1q7g8/handleevent(__syncengine_)~655859.md) — Tells the delegate to handle the specified sync event.
- [`CKSyncEngineEventType`](../cksyncengineeventtype.md) — Describes an event that occurs during a sync operation.
