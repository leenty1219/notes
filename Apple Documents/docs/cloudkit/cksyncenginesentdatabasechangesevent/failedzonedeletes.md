---
title: "failedZoneDeletes"
path: /documentation/cloudkit/cksyncenginesentdatabasechangesevent/failedzonedeletes
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentdatabasechangesevent/failedzonedeletes
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# failedZoneDeletes

*Instance Property*

The unique identifiers of the record zones CloudKit is unable to delete, and the reasons why.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSDictionary<CKRecordZoneID *,NSError *> * failedZoneDeletes;
```

## See Also

### Accessing failed changes

- [`failedZoneSaves`](failedzonesaves.md) — The record zones that CloudKit is unable to modify.
- [`CKSyncEngineFailedZoneSave`](../cksyncenginefailedzonesave.md) — An object that describes an unsuccessful attempt to modify a single record zone.
