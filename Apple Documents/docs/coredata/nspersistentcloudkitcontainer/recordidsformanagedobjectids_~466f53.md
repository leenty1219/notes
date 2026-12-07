---
title: "recordIDsForManagedObjectIDs:"
path: /documentation/coredata/nspersistentcloudkitcontainer/recordidsformanagedobjectids:
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/recordidsformanagedobjectids:
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# recordIDsForManagedObjectIDs:

*Instance Method*

Returns a dictionary that contains the CloudKit record IDs for the specified managed object IDs.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (NSDictionary<NSManagedObjectID *,CKRecordID *> *) recordIDsForManagedObjectIDs:(NSArray<NSManagedObjectID *> *) managedObjectIDs;
```

## Parameters

- `managedObjectIDs`: An array of the managed object IDs.

## Return Value

A dictionary that uses `managedObjectIDs` as its keys, and the [`CKRecord.ID`](../../cloudkit/ckrecord/id.md) of each object’s underlying CloudKit record as its values. The dictionary excludes IDs that don’t have a CloudKit record.

## See Also

### Accessing Records

- [`recordForManagedObjectID:`](recordformanagedobjectid_~5ff747.md) — Returns the CloudKit record for the specified managed object ID.
- [`recordsForManagedObjectIDs:`](recordsformanagedobjectids_~3a9f4c.md) — Returns a dictionary that contains the CloudKit records for the specified managed object IDs.
- [`recordIDForManagedObjectID:`](recordidformanagedobjectid_~dc5501.md) — Returns the CloudKit record ID for the specified managed object ID.
