---
title: "CKDatabase.RecordZoneChange.Deletion"
path: /documentation/cloudkit/ckdatabase/recordzonechange/deletion
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/recordzonechange/deletion
kind: struct
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# CKDatabase.RecordZoneChange.Deletion

*Structure*

A record zone change that represents the deletion of a record.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
struct Deletion
```

## Topics

### Identifying the Deleted Record

- [`recordID`](deletion/recordid.md) — The identifier of the deleted record.
- [`recordType`](deletion/recordtype.md) — The record type of the deleted record.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
