---
title: "deletedZoneIDs"
path: /documentation/cloudkit/cksyncenginesentdatabasechangesevent/deletedzoneids
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentdatabasechangesevent/deletedzoneids
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# deletedZoneIDs

*Instance Property*

The unique identifiers of the deleted record zones.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKRecordZoneID *> * deletedZoneIDs;
```

## See Also

### Accessing successful changes

- [`savedZones`](savedzones.md) — The modified record zones.
