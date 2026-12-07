---
title: "init(zoneName:)"
path: /documentation/cloudkit/ckrecordzone/init(zonename:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/init(zonename:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(zoneName:)

*Initializer*

Creates a record zone object with the specified zone name.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init(zoneName: String)
```

## Parameters

- `zoneName`: The name of the new zone. Zone names inside a user’s private database are unique, consist of up to 255 ASCII characters, and don’t start with an underscore. One way to satisfy the uniqueness of zone names is to create a string from a Universally Unique Identifier (UUID), but you can also use other techniques.

  If this parameter is `nil` or is an empty string, the method throws an exception.

## Return Value

The new custom zone.

## Discussion

Use this method to create a new record zone. The new zone has the name you provide and the zone’s owner is the current user. After creating the zone, save it to the server using a [`CKModifyRecordZonesOperation`](../ckmodifyrecordzonesoperation.md) object or the [`save(_:completionHandler:)`](../ckdatabase/save(__completionhandler_)-32ffr~620f27.md) method of [`CKDatabase`](../ckdatabase.md). You must save the zone to the server before you attempt to save any records to that zone.

Don’t use this method to create a `CKRecordZone` object that corresponds to a zone that already exists in the database. If the zone exists, fetch it using a [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md) object or the [`fetch(withRecordZoneID:completionHandler:)`](../ckdatabase/fetch(withrecordzoneid_completionhandler_)~b821e8.md) method of [`CKDatabase`](../ckdatabase.md).

## See Also

### Creating a Record Zone

- [`init(zoneID:)`](init(zoneid_)~bca5cd.md) — Creates a record zone object with the specified zone ID.
- [`CKRecordZone.ID`](id.md) — An object that uniquely identifies a record zone in a database.
