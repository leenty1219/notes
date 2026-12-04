---
title: "canUpdateRecord(forManagedObjectWith:)"
path: /documentation/coredata/nspersistentcloudkitcontainer/canupdaterecord(formanagedobjectwith:)
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/canupdaterecord(formanagedobjectwith:)
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# canUpdateRecord(forManagedObjectWith:)

*Instance Method*

Returns a Boolean value that indicates whether the user can modify the managed object’s underlying CloudKit record.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func canUpdateRecord(forManagedObjectWith objectID: NSManagedObjectID) -> Bool
```

## Parameters

- `objectID`: The ID of the managed object.

## Return Value

[`true`](../../swift/true.md) if the user can modify the CloudKit record; otherwise, [`false`](../../swift/false.md).

## Discussion

This method returns [`true`](../../swift/true.md) if [`canModifyManagedObjects(in:)`](canmodifymanagedobjects(in_)~a76ba4.md) returns [`true`](../../swift/true.md) and any of the following conditions are true:

- `objectID` is a temporary object identifier.
- The persistent store that contains the managed object isn’t using CloudKit.
- The persistent store manages the user’s private database.
- The persistent store manages the public database, and the user owns the underlying record or Core Data has yet to save the managed object to iCloud.
- The persistent store manages the shared database, and the user has the necessary permissions to update the managed object’s underlying record. For more information, see [`CKShare.ParticipantPermission`](../../cloudkit/ckshare/participantpermission.md).

## See Also

### Checking Permissions

- [`canDeleteRecord(forManagedObjectWith:)`](candeleterecord(formanagedobjectwith_)~10aa14.md) — Returns a Boolean value that indicates whether the user can delete the managed object’s underlying CloudKit record.
- [`canModifyManagedObjects(in:)`](canmodifymanagedobjects(in_)~a76ba4.md) — Returns a Boolean value that indicates whether the user can modify the specified persistent store.
