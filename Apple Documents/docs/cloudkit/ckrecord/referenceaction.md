---
title: "CKRecord.ReferenceAction"
path: /documentation/cloudkit/ckrecord/referenceaction
url: https://developer.apple.com/documentation/cloudkit/ckrecord/referenceaction
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecord.ReferenceAction

*Enumeration*

Constants that indicate the behavior when deleting a referenced record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
enum ReferenceAction
```

## Topics

### Deletion Reference Actions

- [`CKRecord.ReferenceAction.none`](referenceaction/none.md) — A reference action that has no cascading behavior.
- [`CKRecord.ReferenceAction.deleteSelf`](referenceaction/deleteself.md) — A reference action that cascades deletions.

### Initializers

- [`init(rawValue:)`](referenceaction/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Reference Attributes

- [`action`](reference/action-swift.property.md) — The ownership behavior for the records.
- [`recordID`](reference/recordid.md) — The ID of the referenced record.
