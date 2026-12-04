---
title: "rootRecordID"
path: /documentation/cloudkit/ckshare/metadata/rootrecordid
url: https://developer.apple.com/documentation/cloudkit/ckshare/metadata/rootrecordid
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 16.0), iPadOS 10.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12+ (deprecated 13.0), tvOS 10.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 9.0)"
---

# rootRecordID

*Instance Property*

The record ID of the share’s root record.

**Availability:** iOS 10.0+ (deprecated 16.0), iPadOS 10.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12+ (deprecated 13.0), tvOS 10.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 9.0)

```swift
@NSCopying var rootRecordID: CKRecord.ID { get }
```

## Discussion

CloudKit populates this property only for metadata that belongs to a shared record hierarchy. If the metadata is part of a shared record zone, the property returns `nil`. This is because, unlike a shared record hierarchy, a shared record zone doesn’t have a nominated root record.

## See Also

### Accessing the Root Record

- [`hierarchicalRootRecordID`](hierarchicalrootrecordid.md) — The record ID of the shared hierarchy’s root record.
- [`rootRecord`](rootrecord.md) — The share’s root record.
