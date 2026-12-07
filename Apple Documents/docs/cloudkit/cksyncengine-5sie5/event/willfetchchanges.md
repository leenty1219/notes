---
title: "CKSyncEngine.Event.WillFetchChanges"
path: /documentation/cloudkit/cksyncengine-5sie5/event/willfetchchanges
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/willfetchchanges
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.WillFetchChanges

*Structure*

The sync engine is about to fetch changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct WillFetchChanges
```

## Overview

The sync engine delivers the changes themselves via [`CKSyncEngine.Event.FetchedDatabaseChanges`](fetcheddatabasechanges.md) and [`CKSyncEngine.Event.FetchedRecordZoneChanges`](fetchedrecordzonechanges.md).

Note that this event might not always occur every time you call [`fetchChanges(_:)`](../fetchchanges(__)~bc46f3.md). For example, if you call [`fetchChanges(_:)`](../fetchchanges(__)~bc46f3.md) concurrently while the engine is already fetching changes, this event might not be sent. Similarly, if there’s no logged-in account, the engine might short-circuit the call to [`fetchChanges(_:)`](../fetchchanges(__)~bc46f3.md), and this event won’t be sent.

## Topics

### Debugging the event

- [`description`](willfetchchanges/description.md) — The textual description of the event that’s suitable for logging.

### Instance Properties

- [`context`](willfetchchanges/context.md)

### Default Implementations

- [CustomStringConvertible Implementations](willfetchchanges/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Remote database changes

- [`CKSyncEngine.Event.willFetchChanges(_:)`](willfetchchanges(__)~1c5e87.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.fetchedDatabaseChanges(_:)`](fetcheddatabasechanges(__)~f4fde7.md) — The sync engine has fetched new database changes from the server.
- [`CKSyncEngine.Event.FetchedDatabaseChanges`](fetcheddatabasechanges.md) — A type that provides information about fetched database changes.
- [`CKSyncEngine.Event.didFetchChanges(_:)`](didfetchchanges(__)~b9be00.md) — The sync engine finished fetching changes from the server.
- [`CKSyncEngine.Event.DidFetchChanges`](didfetchchanges.md) — A type that provides information about a finished database fetch.
