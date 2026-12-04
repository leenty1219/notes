---
title: "recordIDForManagedObjectID:"
path: /documentation/coredata/nspersistentcloudkitcontainer/recordidformanagedobjectid:
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/recordidformanagedobjectid:
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# recordIDForManagedObjectID:

*Instance Method*

Returns the CloudKit record ID for the specified managed object ID.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (CKRecordID *) recordIDForManagedObjectID:(NSManagedObjectID *) managedObjectID;
```

## Parameters

- `managedObjectID`: The ID of the managed object.

## Return Value

An instance of [`CKRecord.ID`](../../cloudkit/ckrecord/id.md) if the managed object has an underlying CloudKit record; otherwise, `nil`.

## Mentioned in

- [Reading CloudKit Records for Core Data](../reading-cloudkit-records-for-core-data.md)

## See Also

### Accessing Records

- [`recordForManagedObjectID:`](recordformanagedobjectid_~5ff747.md) — Returns the CloudKit record for the specified managed object ID.
- [`recordsForManagedObjectIDs:`](recordsformanagedobjectids_~3a9f4c.md) — Returns a dictionary that contains the CloudKit records for the specified managed object IDs.
- [`recordIDsForManagedObjectIDs:`](recordidsformanagedobjectids_~466f53.md) — Returns a dictionary that contains the CloudKit record IDs for the specified managed object IDs.
