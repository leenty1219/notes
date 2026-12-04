---
title: "fetchSharesInPersistentStore:error:"
path: /documentation/coredata/nspersistentcloudkitcontainer/fetchsharesinpersistentstore:error:
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/fetchsharesinpersistentstore:error:
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# fetchSharesInPersistentStore:error:

*Instance Method*

Returns an array that contains all share records in the specified persistent store.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
- (NSArray<CKShare *> *) fetchSharesInPersistentStore:(NSPersistentStore *) persistentStore error:(NSError **) error;
```

## Parameters

- `persistentStore`: The persistent store that contains the share records. Use `nil` to fetch share records from each of the persistent container’s stores.
- `error`: On return, an error object that contains information about a problem, or `nil` if the method successfully fetches all share records.

## Return Value

An array of [`CKShare`](../../cloudkit/ckshare.md) objects. If the fetch is successful, but Core Data doesn’t find any share records, the method returns an empty array.

## Discussion

Use a fetched share record to manage its participants and their permissions, or assign data directly to it. A share record is a subclass of [`CKRecord`](../../cloudkit/ckrecord.md), which means you can store any data you choose in the underlying record to meet your specific needs. For more information, see [`CKShare`](../../cloudkit/ckshare.md).

If you modify a share record, you must save it using the [`persistUpdatedShare:inPersistentStore:completion:`](persistupdatedshare_inpersistentstore_completion_~92d6ca.md) method.

> **Note**
>
>  This method fetches known share records only. It doesn’t attempt to discover additional record zones or share records in the persistent store’s CloudKit database.

## See Also

### Sharing Objects

- [Accepting Share Invitations in a SwiftUI App](../accepting-share-invitations-in-a-swiftui-app.md) — Adapt your app to use UIKit’s application and scene delegates so it can process CloudKit share invitations.
- [`acceptShareInvitationsFromMetadata:intoPersistentStore:completion:`](acceptshareinvitationsfrommetadata_intopersistentstore_completion_~0786fc.md) — Accepts one or more invitations to participate in sharing using the specified metadata.
- [`fetchParticipantsMatchingLookupInfos:intoPersistentStore:completion:`](fetchparticipantsmatchinglookupinfos_intopersistentstore_completion_~41afe7.md) — Fetches all participants that match the specified critieria.
- [`fetchSharesMatchingObjectIDs:error:`](fetchsharesmatchingobjectids_error_~d57538.md) — Returns a dictionary that contains the share records that CloudKit associates with specified managed object IDs.
- [`persistUpdatedShare:inPersistentStore:completion:`](persistupdatedshare_inpersistentstore_completion_~92d6ca.md) — Saves the share record and schedules it for export to iCloud.
- [`shareManagedObjects:toShare:completion:`](sharemanagedobjects_toshare_completion_~83ed44.md) — Associates the specified managed objects with a new or existing share record.
