---
title: "recordZones(for:)"
path: /documentation/cloudkit/ckdatabase/recordzones(for:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/recordzones(for:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# recordZones(for:)

*Instance Method*

Fetches the specified record zones and returns them to an awaiting caller.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func recordZones(for ids: [CKRecordZone.ID]) async throws -> [CKRecordZone.ID : Result<CKRecordZone, any Error>]
```

## Parameters

- `ids`: The identifiers of the record zones to fetch.

## Return Value

A dictionary that contains the fetched record zones. The dictionary uses the specified record zone identifiers as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding fetched record zone, or an error that describes why CloudKit can’t provide that record zone.

## Discussion

This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account; otherwise, the returned dictionary includes any individual record zone errors.

For information on a more configurable way to fetch specific record zones, see [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md).

## See Also

### Fetching Record Zones

- [`fetch(withRecordZoneIDs:completionHandler:)`](fetch(withrecordzoneids_completionhandler_)~5d97bb.md) — Fetches the specified record zones and delivers them to a completion handler.
- [`fetchAllRecordZones(completionHandler:)`](fetchallrecordzones(completionhandler_)~c3814c.md) — Fetches all record zones from the current database.
- [`fetch(withRecordZoneID:completionHandler:)`](fetch(withrecordzoneid_completionhandler_)~b821e8.md) — Fetches a specific record zone.
