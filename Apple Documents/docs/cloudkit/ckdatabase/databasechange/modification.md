---
title: "CKDatabase.DatabaseChange.Modification"
path: /documentation/cloudkit/ckdatabase/databasechange/modification
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/databasechange/modification
kind: struct
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# CKDatabase.DatabaseChange.Modification

*Structure*

A database change that represents the modification of a record zone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
struct Modification
```

## Topics

### Identifying the Modified Record Zone

- [`zoneID`](modification/zoneid.md) — The identifier of the modified record zone.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
