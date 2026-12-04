---
title: "savedZones"
path: /documentation/cloudkit/cksyncenginesentdatabasechangesevent/savedzones
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesentdatabasechangesevent/savedzones
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# savedZones

*Instance Property*

The modified record zones.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, copy, readonly) NSArray<CKRecordZone *> * savedZones;
```

## See Also

### Accessing successful changes

- [`deletedZoneIDs`](deletedzoneids.md) — The unique identifiers of the deleted record zones.
