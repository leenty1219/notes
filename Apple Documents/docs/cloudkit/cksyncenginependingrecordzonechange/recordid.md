---
title: "recordID"
path: /documentation/cloudkit/cksyncenginependingrecordzonechange/recordid
url: https://developer.apple.com/documentation/cloudkit/cksyncenginependingrecordzonechange/recordid
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# recordID

*Instance Property*

The identifier of the modified record.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) CKRecordID * recordID;
```

## See Also

### Accessing the modified record

- [`type`](type.md) — The type of change to make.
- [`CKSyncEnginePendingRecordZoneChangeType`](../cksyncenginependingrecordzonechangetype.md) — A type of change in a record zone that needs to be sent to the server.
