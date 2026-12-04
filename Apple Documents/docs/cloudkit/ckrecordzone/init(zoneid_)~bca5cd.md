---
title: "init(zoneID:)"
path: /documentation/cloudkit/ckrecordzone/init(zoneid:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/init(zoneid:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(zoneID:)

*Initializer*

Creates a record zone object with the specified zone ID.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init(zoneID: CKRecordZone.ID)
```

## Parameters

- `zoneID`: The ID for the new zone. This parameter must not be `nil`.

## Return Value

The custom record zone.

## Discussion

Use this method when you want to create a new record zone from the information in a zone ID. After creating the zone, save it to the server using a [`CKModifyRecordZonesOperation`](../ckmodifyrecordzonesoperation.md) object or the [`save(_:completionHandler:)`](../ckdatabase/save(__completionhandler_)-32ffr~620f27.md) method of [`CKDatabase`](../ckdatabase.md).

Don’t use this method to create a [`CKRecordZone`](../ckrecordzone.md) object that corresponds to a zone that already exists in the database. If the zone exists, fetch it using a [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md) object or the [`fetch(withRecordZoneID:completionHandler:)`](../ckdatabase/fetch(withrecordzoneid_completionhandler_)~b821e8.md) method of [`CKDatabase`](../ckdatabase.md).

## See Also

### Creating a Record Zone

- [`init(zoneName:)`](init(zonename_)~8de7c5.md) — Creates a record zone object with the specified zone name.
- [`CKRecordZone.ID`](id.md) — An object that uniquely identifies a record zone in a database.
