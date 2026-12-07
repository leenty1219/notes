---
title: "zoneWideSharing"
path: /documentation/cloudkit/ckrecordzone/capabilities-swift.struct/zonewidesharing
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/capabilities-swift.struct/zonewidesharing
kind: property
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# zoneWideSharing

*Type Property*

A capability for sharing the entire contents of a record zone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var zoneWideSharing: CKRecordZone.Capabilities { get }
```

## Discussion

CloudKit allows you to share custom record zones that you create in the user’s private database. For more information, see [Shared Records](../../shared-records.md).

## See Also

### Zone Capabilities

- [`atomic`](atomic.md) — A capability that allows atomic changes of multiple records.
- [`fetchChanges`](fetchchanges.md) — A capability for fetching only the changed records from a zone.
- [`sharing`](sharing.md) — A capability for sharing a specific hierarchy of records.
