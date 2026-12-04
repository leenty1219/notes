---
title: "savedRecords"
path: /documentation/cloudkit/cksyncenginesentrecordzonechangesevent/savedrecords
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentrecordzonechangesevent/savedrecords
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# savedRecords

*Instance Property*

The modified records.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKRecord *> * savedRecords;
```

## See Also

### Accessing successful changes

- [`deletedRecordIDs`](deletedrecordids.md) — The unique identifiers of the deleted records.
