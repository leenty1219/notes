---
title: "recordID"
path: /documentation/cloudkit/ckrecord/reference/recordid
url: https://developer.apple.com/documentation/cloudkit/ckrecord/reference/recordid
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# recordID

*Instance Property*

The ID of the referenced record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var recordID: CKRecord.ID { get }
```

## Discussion

Use the ID in this property to fetch the record on the other end of the link.

## See Also

### Getting the Reference Attributes

- [`action`](action-swift.property.md) — The ownership behavior for the records.
- [`CKRecord.ReferenceAction`](../referenceaction.md) — Constants that indicate the behavior when deleting a referenced record.
