---
title: "recordZone(for:)"
path: /documentation/cloudkit/ckdatabase/recordzone(for:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/recordzone(for:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# recordZone(for:)

*Instance Method*

Fetches a specific record zone.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func recordZone(for zoneID: CKRecordZone.ID) async throws -> CKRecordZone
```

## Parameters

- `zoneID`: The identifier of the record zone to fetch.

## Return Value

The fetched record zone.

## Discussion

This method throws an error if the request fails, such as when the zone does not exist, the network is unavailable or the device doesn’t have an active iCloud account.

For information on a more convenient way to fetch specific record zones, see [`recordZones(for:)`](recordzones(for_)~e29288.md).
