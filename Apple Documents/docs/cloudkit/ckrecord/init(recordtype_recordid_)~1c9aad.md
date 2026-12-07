---
title: "init(recordType:recordID:)"
path: /documentation/cloudkit/ckrecord/init(recordtype:recordid:)
url: https://developer.apple.com/documentation/cloudkit/ckrecord/init(recordtype:recordid:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+"
---

# init(recordType:recordID:)

*Initializer*

Creates a record using an ID that you provide.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+

```swift
convenience init(recordType: CKRecord.RecordType, recordID: CKRecord.ID = CKRecord.ID())
```

## Parameters

- `recordType`: A string that represents the type of record that you want to create. You can’t change the record type after initialization. You define the record types that your app supports and use them to distinguish between records with different types of data. This parameter must not be `nil` or contain an empty string.

  A record type must consist of one or more alphanumeric characters and must start with a letter. CloudKit permits the use of underscores, but not spaces.
- `recordID`: The ID to assign to the record. When creating the ID, you can specify the zone where you want to store the record. You should provide a value that is unique across all records and may not provide `nil`.

## Discussion

Use this method to initialize a new record object with the specified ID. The newly created record contains no data.

Upon creation, record objects exist only in memory on the local device. Save the record using a [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md) object or by using the [`save(_:completionHandler:)`](../ckdatabase/save(__completionhandler_)-3tatz~000675.md) method to transfer the record’s contents to the server.

## See Also

### Creating a Record

- [`CKRecord.RecordType`](recordtype-swift.typealias.md) — The data type that CloudKit requires for record types.
- [`CKRecord.FieldKey`](fieldkey.md) — The data type that CloudKit requires for record field names.
- [`init(recordType:zoneID:)`](init(recordtype_zoneid_)~88fa73.md) — Creates a record in the specified zone. *(deprecated)*
