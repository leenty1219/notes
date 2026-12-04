---
title: "CKDatabase.DatabaseChange.Deletion.Reason"
path: /documentation/cloudkit/ckdatabase/databasechange/deletion/reason-swift.enum
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/databasechange/deletion/reason-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKDatabase.DatabaseChange.Deletion.Reason

*Enumeration*

Constants that represent why a record zone was deleted.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum Reason
```

## Topics

### Enumeration Cases

- [`CKDatabase.DatabaseChange.Deletion.Reason.deleted`](reason-swift.enum/deleted.md) — Your app deleted the record zone.
- [`CKDatabase.DatabaseChange.Deletion.Reason.encryptedDataReset`](reason-swift.enum/encrypteddatareset.md) — The user chose to reset all encrypted data for their account.
- [`CKDatabase.DatabaseChange.Deletion.Reason.purged`](reason-swift.enum/purged.md) — A deletion from the user via the iCloud storage UI.

## Relationships

### Conforms To

- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
