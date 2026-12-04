---
title: "CKSyncEngine.Event.DidFetchRecordZoneChanges"
path: /documentation/cloudkit/cksyncengine-5sie5/event/didfetchrecordzonechanges
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/didfetchrecordzonechanges
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.DidFetchRecordZoneChanges

*Structure*

A type that provides information about a finished record zone fetch.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct DidFetchRecordZoneChanges
```

## Topics

### Identifying the record zone

- [`zoneID`](didfetchrecordzonechanges/zoneid.md) — The associated record zone’s unique identifier.

### Handling errors

- [`error`](didfetchrecordzonechanges/error.md) — An error that describes the cause of a failed fetch operation.

### Debugging the event

- [`description`](didfetchrecordzonechanges/description.md) — The textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](didfetchrecordzonechanges/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Remote record zone changes

- [`CKSyncEngine.Event.willFetchRecordZoneChanges(_:)`](willfetchrecordzonechanges(__)~8268b7.md) — The sync engine is about to fetch record zone changes from the server for a specific zone.
- [`CKSyncEngine.Event.WillFetchRecordZoneChanges`](willfetchrecordzonechanges.md) — A type that provides information about an imminent fetch of changes in a record zone.
- [`CKSyncEngine.Event.fetchedRecordZoneChanges(_:)`](fetchedrecordzonechanges(__)~74ee7f.md) — The sync engine fetched new record zone changes from the server.
- [`CKSyncEngine.Event.FetchedRecordZoneChanges`](fetchedrecordzonechanges.md) — A type that provides information about fetched record zone changes.
- [`CKSyncEngine.Event.didFetchRecordZoneChanges(_:)`](didfetchrecordzonechanges(__)~2f4c8b.md) — The sync engine has completed fetching record zone changes from the server for a specific zone.
