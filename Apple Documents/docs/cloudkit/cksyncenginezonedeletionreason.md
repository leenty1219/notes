---
title: "CKSyncEngineZoneDeletionReason"
path: /documentation/cloudkit/cksyncenginezonedeletionreason
url: https://developer.apple.com/documentation/cloudkit/cksyncenginezonedeletionreason
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineZoneDeletionReason

*Enumeration*

Describes the reason for a record zone deletion.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum CKSyncEngineZoneDeletionReason
```

## Topics

### Deletion reasons

- [`CKSyncEngineZoneDeletionReason.deleted`](cksyncenginezonedeletionreason/deleted.md) — Your app deleted the record zone.
- [`CKSyncEngineZoneDeletionReason.encryptedDataReset`](cksyncenginezonedeletionreason/encrypteddatareset.md) — The owner of the iCloud account reset their encrypted data.
- [`CKSyncEngineZoneDeletionReason.purged`](cksyncenginezonedeletionreason/purged.md) — The owner of the iCloud account purged your app’s data using the Settings app.

### Initializers

- [`init(rawValue:)`](cksyncenginezonedeletionreason/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing changes

- [`deletions`](cksyncengine-5sie5/event/fetcheddatabasechanges/deletions.md) — The fetched record zone deletions.
- [`modifications`](cksyncengine-5sie5/event/fetcheddatabasechanges/modifications.md) — The fetched record zone modifications.
