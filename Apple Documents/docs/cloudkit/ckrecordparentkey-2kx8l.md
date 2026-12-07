---
title: "CKRecordParentKey"
path: /documentation/cloudkit/ckrecordparentkey-2kx8l
url: https://developer.apple.com/documentation/cloudkit/ckrecordparentkey-2kx8l
kind: var
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordParentKey

*Global Variable*

The key constant that a record uses for its CKRecord.parent.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
extern CKRecordFieldKey const CKRecordParentKey;
```

## See Also

### Accessing the Record’s Fields

- [`objectForKey:`](ckrecord/objectforkey_~a8d9dd.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`setObject:forKey:`](ckrecord/setobject_forkey_~124612.md) — Stores an object in the record using the specified key.
- [`setObject:forKeyedSubscript:`](ckrecord/setobject_forkeyedsubscript_~f08b8e.md) — Stores an object in the record using the specified key.
- [`allKeys`](ckrecord/allkeys.md) — Returns an array of the record’s keys.
- [`changedKeys`](ckrecord/changedkeys.md) — Returns an array of keys with recent changes to their values.
- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordCreationDateKey`](ckrecordcreationdatekey.md) — A key constant that a record uses for its CKRecord.creationDate.
- [`CKRecordCreatorUserRecordIDKey`](ckrecordcreatoruserrecordidkey.md) — A key constant that a record uses for its CKRecord.creatorUserRecordID.
- [`CKRecordLastModifiedUserRecordIDKey`](ckrecordlastmodifieduserrecordidkey.md) — A key constant that a record uses for its CKRecord.lastModifiedUserRecordID.
- [`CKRecordModificationDateKey`](ckrecordmodificationdatekey.md) — A key constant that a record uses for its CKRecord.modificationDate.
- [`CKRecordRecordIDKey`](ckrecordrecordidkey.md) — A key constant that a record uses for its CKRecord.recordID.
- [`CKRecordShareKey`](ckrecordsharekey-rrat.md) — The key constant that a record uses for its CKRecord.share.
