---
title: "fetch(withRecordZoneIDs:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withrecordzoneids:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withrecordzoneids:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# fetch(withRecordZoneIDs:completionHandler:)

*Instance Method*

Fetches the specified record zones and delivers them to a completion handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func fetch(withRecordZoneIDs zoneIDs: [CKRecordZone.ID], completionHandler: @escaping @Sendable (Result<[CKRecordZone.ID : Result<CKRecordZone, any Error>], any Error>) -> Void)
```

## Parameters

- `zoneIDs`: The identifiers of the record zones to fetch.
- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- A [`Result`](../../swift/result.md) that contains either a dictionary of fetched record zones, or an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account. When present, the dictionary uses the identifiers you specify in `zoneIDs` as its keys. The value of each key is a [`Result`](../../swift/result.md) that contains either the corresponding fetched record zone, or an error that describes why CloudKit can’t provide that record zone.

For information on a more configurable way to fetch specific record zones, see [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md).

## See Also

### Fetching Record Zones

- [`recordZones(for:)`](recordzones(for_)~e29288.md) — Fetches the specified record zones and returns them to an awaiting caller.
- [`fetchAllRecordZones(completionHandler:)`](fetchallrecordzones(completionhandler_)~c3814c.md) — Fetches all record zones from the current database.
- [`fetch(withRecordZoneID:completionHandler:)`](fetch(withrecordzoneid_completionhandler_)~b821e8.md) — Fetches a specific record zone.
