---
title: "failedRecordDeletes"
path: /documentation/cloudkit/cksyncenginesentrecordzonechangesevent/failedrecorddeletes
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentrecordzonechangesevent/failedrecorddeletes
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# failedRecordDeletes

*Instance Property*

The unique identifiers of the records CloudKit is unable to delete, and the reasons why.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSDictionary<CKRecordID *,NSError *> * failedRecordDeletes;
```

## See Also

### Accessing failed changes

- [`failedRecordSaves`](failedrecordsaves.md) — The records that CloudKit is unable to modify.
- [`CKSyncEngineFailedRecordSave`](../cksyncenginefailedrecordsave.md) — A type that describes an unsuccessful attempt to modify an individual record.
