---
title: "canModifyManagedObjects(in:)"
path: /documentation/coredata/nspersistentcloudkitcontainer/canmodifymanagedobjects(in:)
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/canmodifymanagedobjects(in:)
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# canModifyManagedObjects(in:)

*Instance Method*

Returns a Boolean value that indicates whether the user can modify the specified persistent store.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func canModifyManagedObjects(in store: NSPersistentStore) -> Bool
```

## Parameters

- `store`: The persistent store.

## Return Value

[`true`](../../swift/true.md) if the user can modify records in the persistent store’s CloudKit database; otherwise, [`false`](../../swift/false.md).

## Discussion

Use this method to determine whether the user is able to write any records to the CloudKit database. To find out if the user can modify a specific object, use the [`canUpdateRecord(forManagedObjectWith:)`](canupdaterecord(formanagedobjectwith_)~50971b.md) and [`canDeleteRecord(forManagedObjectWith:)`](candeleterecord(formanagedobjectwith_)~10aa14.md) methods instead.

This method always returns [`true`](../../swift/true.md) for persistent stores that manage the user’s private CloudKit database.

## See Also

### Checking Permissions

- [`canUpdateRecord(forManagedObjectWith:)`](canupdaterecord(formanagedobjectwith_)~50971b.md) — Returns a Boolean value that indicates whether the user can modify the managed object’s underlying CloudKit record.
- [`canDeleteRecord(forManagedObjectWith:)`](candeleterecord(formanagedobjectwith_)~10aa14.md) — Returns a Boolean value that indicates whether the user can delete the managed object’s underlying CloudKit record.
