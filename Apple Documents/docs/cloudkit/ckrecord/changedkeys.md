---
title: "changedKeys"
path: /documentation/cloudkit/ckrecord/changedkeys
url: https://developer.apple.com/documentation/cloudkit/ckrecord/changedkeys
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# changedKeys

*Instance Method*

Returns an array of keys with recent changes to their values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
- (NSArray<NSString *> *) changedKeys;
```

## Return Value

An array of keys with changed values since downloading or saving the record. If there aren’t any changed keys, this method returns an empty array.

## See Also

### Accessing the Record’s Fields

- [`objectForKey:`](objectforkey_~a8d9dd.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`setObject:forKey:`](setobject_forkey_~124612.md) — Stores an object in the record using the specified key.
- [`setObject:forKeyedSubscript:`](setobject_forkeyedsubscript_~f08b8e.md) — Stores an object in the record using the specified key.
- [`allKeys`](allkeys.md) — Returns an array of the record’s keys.
- [`CKRecordKeyValueSetting`](../ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordCreationDateKey`](../ckrecordcreationdatekey.md) — A key constant that a record uses for its CKRecord.creationDate.
- [`CKRecordCreatorUserRecordIDKey`](../ckrecordcreatoruserrecordidkey.md) — A key constant that a record uses for its CKRecord.creatorUserRecordID.
- [`CKRecordLastModifiedUserRecordIDKey`](../ckrecordlastmodifieduserrecordidkey.md) — A key constant that a record uses for its CKRecord.lastModifiedUserRecordID.
- [`CKRecordModificationDateKey`](../ckrecordmodificationdatekey.md) — A key constant that a record uses for its CKRecord.modificationDate.
- [`CKRecordRecordIDKey`](../ckrecordrecordidkey.md) — A key constant that a record uses for its CKRecord.recordID.
- [`CKRecordParentKey`](../ckrecordparentkey-2kx8l.md) — The key constant that a record uses for its CKRecord.parent.
- [`CKRecordShareKey`](../ckrecordsharekey-rrat.md) — The key constant that a record uses for its CKRecord.share.
