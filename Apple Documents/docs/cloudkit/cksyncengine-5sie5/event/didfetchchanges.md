---
title: "CKSyncEngine.Event.DidFetchChanges"
path: /documentation/cloudkit/cksyncengine-5sie5/event/didfetchchanges
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/didfetchchanges
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.DidFetchChanges

*Structure*

A type that provides information about a finished database fetch.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct DidFetchChanges
```

## Topics

### Debugging the event

- [`description`](didfetchchanges/description.md) — The textual description of the event that’s suitable for logging.

### Instance Properties

- [`context`](didfetchchanges/context.md)

### Default Implementations

- [CustomStringConvertible Implementations](didfetchchanges/customstringconvertible-implementations.md)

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
- [`CKSyncEngine.Event.WillFetchChanges`](willfetchchanges.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.fetchedDatabaseChanges(_:)`](fetcheddatabasechanges(__)~f4fde7.md) — The sync engine has fetched new database changes from the server.
- [`CKSyncEngine.Event.FetchedDatabaseChanges`](fetcheddatabasechanges.md) — A type that provides information about fetched database changes.
- [`CKSyncEngine.Event.didFetchChanges(_:)`](didfetchchanges(__)~b9be00.md) — The sync engine finished fetching changes from the server.
