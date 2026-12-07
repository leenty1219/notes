---
title: "recordsForManagedObjectIDs:"
path: /documentation/coredata/nspersistentcloudkitcontainer/recordsformanagedobjectids:
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/recordsformanagedobjectids:
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# recordsForManagedObjectIDs:

*Instance Method*

Returns a dictionary that contains the CloudKit records for the specified managed object IDs.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (NSDictionary<NSManagedObjectID *,CKRecord *> *) recordsForManagedObjectIDs:(NSArray<NSManagedObjectID *> *) managedObjectIDs;
```

## Parameters

- `managedObjectIDs`: An array of managed object IDs.

## Return Value

A dictionary that uses `managedObjectIDs` as its keys, and each object’s underlying [`CKRecord`](../../cloudkit/ckrecord.md) as its values. The dictionary excludes IDs that don’t have a CloudKit record.

## Mentioned in

- [Reading CloudKit Records for Core Data](../reading-cloudkit-records-for-core-data.md)

## See Also

### Accessing Records

- [`recordForManagedObjectID:`](recordformanagedobjectid_~5ff747.md) — Returns the CloudKit record for the specified managed object ID.
- [`recordIDForManagedObjectID:`](recordidformanagedobjectid_~dc5501.md) — Returns the CloudKit record ID for the specified managed object ID.
- [`recordIDsForManagedObjectIDs:`](recordidsformanagedobjectids_~466f53.md) — Returns a dictionary that contains the CloudKit record IDs for the specified managed object IDs.
