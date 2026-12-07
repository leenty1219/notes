---
title: "deletedRecordIDs"
path: /documentation/cloudkit/cksyncenginesentrecordzonechangesevent/deletedrecordids
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentrecordzonechangesevent/deletedrecordids
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# deletedRecordIDs

*Instance Property*

The unique identifiers of the deleted records.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKRecordID *> * deletedRecordIDs;
```

## See Also

### Accessing successful changes

- [`savedRecords`](savedrecords.md) — The modified records.
