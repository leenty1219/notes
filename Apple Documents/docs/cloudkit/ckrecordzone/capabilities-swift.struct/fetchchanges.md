---
title: "fetchChanges"
path: /documentation/cloudkit/ckrecordzone/capabilities-swift.struct/fetchchanges
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/capabilities-swift.struct/fetchchanges
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# fetchChanges

*Type Property*

A capability for fetching only the changed records from a zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
static var fetchChanges: CKRecordZone.Capabilities { get }
```

## Discussion

This capability makes the creation of offline caches more efficient. Instead of fetching the entire record every time, use [`CKFetchRecordZoneChangesOperation`](../../ckfetchrecordzonechangesoperation.md) to fetch only the changed values, and use the data it returns to update your cache. This minimizes the amount of data you receive from the server.

## See Also

### Zone Capabilities

- [`atomic`](atomic.md) — A capability that allows atomic changes of multiple records.
- [`sharing`](sharing.md) — A capability for sharing a specific hierarchy of records.
- [`zoneWideSharing`](zonewidesharing.md) — A capability for sharing the entire contents of a record zone.
