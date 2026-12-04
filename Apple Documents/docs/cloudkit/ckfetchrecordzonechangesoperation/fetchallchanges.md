---
title: "fetchAllChanges"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/fetchallchanges
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/fetchallchanges
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# fetchAllChanges

*Instance Property*

A Boolean value that indicates whether to send repeated requests to the server.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var fetchAllChanges: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the operation sends repeat requests to the server until it fetches all changes. CloudKit executes the handler you set on the [`recordZoneFetchResultBlock`](recordzonefetchresultblock.md) property with a change token after each request.

The default value is [`true`](../../swift/true.md).

## See Also

### Configuring the Zone Change Operation

- [`configurationsByRecordZoneID`](configurationsbyrecordzoneid.md) — A dictionary of configurations for fetching change operations by zone identifier.
- [`CKFetchRecordZoneChangesOperation.ZoneConfiguration`](zoneconfiguration.md) — A configuration object that describes the information to fetch from a record zone.
- [`recordZoneIDs`](recordzoneids.md) — The IDs of the record zones that contain the records to fetch.
