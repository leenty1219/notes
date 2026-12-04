---
title: "initWithRecordsToSave:recordIDsToDelete:"
path: /documentation/cloudkit/ckmodifyrecordsoperation/initwithrecordstosave:recordidstodelete:
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordsoperation/initwithrecordstosave:recordidstodelete:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# initWithRecordsToSave:recordIDsToDelete:

*Instance Method*

Creates an operation for modifying the specified records.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
- (instancetype) initWithRecordsToSave:(NSArray<CKRecord *> *) records recordIDsToDelete:(NSArray<CKRecordID *> *) recordIDs;
```

## Parameters

- `records`: The records to save. You can specify `nil` for this parameter.
- `recordIDs`: The IDs of the records to delete. You can specify `nil` for this parameter.

## Discussion

The records that you intend to save or delete must all reside in the same database, which you specify when you configure the operation. If your app saves a record in a database that doesn’t exist, the server creates the database.

## See Also

### Creating a Modify Record Operation

- [`init()`](init().md) — Creates an empty modify records operation.
