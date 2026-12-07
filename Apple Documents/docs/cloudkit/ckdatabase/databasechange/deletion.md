---
title: "CKDatabase.DatabaseChange.Deletion"
path: /documentation/cloudkit/ckdatabase/databasechange/deletion
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/databasechange/deletion
kind: struct
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# CKDatabase.DatabaseChange.Deletion

*Structure*

A database change that represents the deletion of a record zone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
struct Deletion
```

## Topics

### Identifying the Deleted Record Zone

- [`zoneID`](deletion/zoneid.md) — The identifier of the deleted record zone.
- [`purged`](deletion/purged.md) — A Boolean value that indicates whether the user deleted the record zone when managing their iCloud storage. *(deprecated)*

### Instance Properties

- [`reason`](deletion/reason-swift.property.md)

### Enumerations

- [`CKDatabase.DatabaseChange.Deletion.Reason`](deletion/reason-swift.enum.md) — Constants that represent why a record zone was deleted.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
