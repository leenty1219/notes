---
title: "initWithRecordType:"
path: /documentation/cloudkit/ckrecord/initwithrecordtype:
url: https://developer.apple.com/documentation/cloudkit/ckrecord/initwithrecordtype:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# initWithRecordType:

*Instance Method*

Creates a new record of the specified type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
- (instancetype) initWithRecordType:(CKRecordType) recordType;
```

## Parameters

- `recordType`: A string that represents the type of record that you want to create. You can’t change the record type after initialization. You define the record types that your app supports and use them to distinguish between records with different types of data. This parameter must not be `nil` or contain an empty string.

  A record type must consist of one or more alphanumeric characters and must start with a letter. CloudKit permits the use of underscores, but not spaces.

## Return Value

An initialized record object.

## Mentioned in

- [Designing and Creating a CloudKit Database](../designing-and-creating-a-cloudkit-database.md)

## Discussion

Use this method to initialize a new record object in the default zone of the database. The newly created record contains no data in any of its fields and receives a unique ID.

```objc
// Create a new record of type "employee".
CKRecord* myRecord = [[CKRecord alloc] initWithRecordType:@"employee"];
```

New records exist only in memory until you explicitly save them to iCloud. In addition, new records are sparse by default and have no values for the fields you define. Until you set the value of a key explicitly, getting the value of a key in a new record returns `nil`. Even though a record has an associated type, CloudKit ignores the type information until you save the record.

Save the record using a [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md) object or by using the [`save(_:completionHandler:)`](../ckdatabase/save(__completionhandler_)-3tatz~000675.md) method of [`CKDatabase`](../ckdatabase.md) to transfer the record’s contents to the server.

## See Also

### Creating a Record

- [`initWithRecordType:zoneID:`](initwithrecordtype_zoneid_~e8f6dc.md) — Creates a record in the specified zone.
- [`initWithRecordType:recordID:`](initwithrecordtype_recordid_~286dd2.md) — Creates a record using an ID that you provide.
- [`CKRecordType`](../ckrecordtype.md) — A data type that CloudKit requires for record types.
- [`CKRecordTypeShare`](../ckrecordtypeshare-8b6yt.md) — The system type that identifies a share record.
- [`CKRecordTypeUserRecord`](../ckrecordtypeuserrecord-49k30.md) — The system type that identifies a user record.
- [`CKRecordFieldKey`](../ckrecordfieldkey.md) — A data type that CloudKit requires for record field names.
