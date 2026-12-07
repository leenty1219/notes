---
title: "NSPersistentHistoryChangeType"
path: /documentation/coredata/nspersistenthistorychangetype
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangetype
kind: enum
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryChangeType

*Enumeration*

The types of changes to managed objects reflected in persistent history.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum NSPersistentHistoryChangeType
```

## Topics

### Change Types

- [`NSPersistentHistoryChangeType.delete`](nspersistenthistorychangetype/delete.md) — The deletion of a managed object from the persistent store.
- [`NSPersistentHistoryChangeType.insert`](nspersistenthistorychangetype/insert.md) — The insertion of a managed object into the persistent store.
- [`NSPersistentHistoryChangeType.update`](nspersistenthistorychangetype/update.md) — An update to a managed object’s properties in the persistent store.

### Initializers

- [`init(rawValue:)`](nspersistenthistorychangetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting Change Details

- [`changeID`](nspersistenthistorychange/changeid.md) — The change’s numeric identifier.
- [`changeType`](nspersistenthistorychange/changetype.md) — The type of change to the managed object in the persistent store.
- [`changedObjectID`](nspersistenthistorychange/changedobjectid.md) — The identifier of the managed object that changed. (swift) Declaration: @property(readonly, copy) NSManagedObjectID *changedObjectID; (objc) Availability: iOS: 11.0 — iPadOS: 11.0 — Mac Catalyst: 13.1 — macOS: 10.13 — tvOS: 11.0 — vision...
- [`tombstone`](nspersistenthistorychange/tombstone.md) — A dictionary of attributes marked for preservation after deletion, and their values when deleted.
- [`transaction`](nspersistenthistorychange/transaction.md) — The persistent history transaction containing this change.
- [`updatedProperties`](nspersistenthistorychange/updatedproperties.md) — The set of properties that were updated on the managed object.
