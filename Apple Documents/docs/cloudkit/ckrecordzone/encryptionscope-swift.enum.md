---
title: "CKRecordZone.EncryptionScope"
path: /documentation/cloudkit/ckrecordzone/encryptionscope-swift.enum
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/encryptionscope-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CKRecordZone.EncryptionScope

*Enumeration*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum EncryptionScope
```

## Topics

### Enumeration Cases

- [`CKRecordZone.EncryptionScope.perRecord`](encryptionscope-swift.enum/perrecord.md) — Zone uses per-record encryption keys for any encrypted values on a record or share.
- [`CKRecordZone.EncryptionScope.perZone`](encryptionscope-swift.enum/perzone.md) — Zone uses per-zone encryption keys for encrypted values across all records and the zone-wide share, if present.

### Initializers

- [`init(rawValue:)`](encryptionscope-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
