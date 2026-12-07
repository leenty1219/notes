---
title: "hierarchicalRootRecordID"
path: /documentation/cloudkit/ckshare/metadata/hierarchicalrootrecordid
url: https://developer.apple.com/documentation/cloudkit/ckshare/metadata/hierarchicalrootrecordid
kind: property
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# hierarchicalRootRecordID

*Instance Property*

The record ID of the shared hierarchy’s root record.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@NSCopying var hierarchicalRootRecordID: CKRecord.ID? { get }
```

## Discussion

CloudKit populates this property only for metadata that belongs to a shared record hierarchy. If the metadata is part of a shared record zone, the property is `nil`. This is because, unlike a shared record hierarchy, a shared record zone doesn’t have a nominated root record.

## See Also

### Accessing the Root Record

- [`rootRecord`](rootrecord.md) — The share’s root record.
- [`rootRecordID`](rootrecordid.md) — The record ID of the share’s root record. *(deprecated)*
