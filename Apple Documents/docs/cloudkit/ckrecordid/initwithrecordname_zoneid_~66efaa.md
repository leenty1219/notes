---
title: "initWithRecordName:zoneID:"
path: /documentation/cloudkit/ckrecordid/initwithrecordname:zoneid:
url: https://developer.apple.com/documentation/cloudkit/ckrecordid/initwithrecordname:zoneid:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# initWithRecordName:zoneID:

*Instance Method*

Creates a new record ID with the specified name and zone information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
- (instancetype) initWithRecordName:(NSString *) recordName zoneID:(CKRecordZoneID *) zoneID;
```

## Parameters

- `recordName`: The name that identifies the record. The string must contain only ASCII characters, must not exceed 255 characters, and must not start with an underscore. If you specify an empty string for this parameter, the method throws an exception.
- `zoneID`: The ID of the zone where you want to store the record. This parameter must not be `nil`.

## Return Value

An initialized record ID object.

## Discussion

Use this method when you create or search for records in a zone other than the default zone. The value in the `zoneID` parameter must represent a zone that already exists in the database. If the record zone doesn’t exist, save the corresponding [`CKRecordZone`](../ckrecordzone.md) object to the database before attempting to save any [`CKRecord`](../ckrecord.md) objects in that zone.

## See Also

### Creating a Record ID

- [`init(recordName:)`](../ckrecord/id/init(recordname_)~7c4c2e.md) — Creates a new record ID with the specified name in the default zone.
- [`CKRecordNameZoneWideShare`](../ckrecordnamezonewideshare.md) — The name of a share record that manages a shared record zone.
