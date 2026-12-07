---
title: "setObject:forKeyedSubscript:"
path: /documentation/cloudkit/ckrecord/setobject:forkeyedsubscript:
url: https://developer.apple.com/documentation/cloudkit/ckrecord/setobject:forkeyedsubscript:
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# setObject:forKeyedSubscript:

*Instance Method*

Stores an object in the record using the specified key.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
- (void) setObject:(id<CKRecordValue>) object forKeyedSubscript:(CKRecordFieldKey) key;
```

## Parameters

- `object`: The object to store using the specified key. It must be one of the data types in [Supported Data Types](../ckrecord.md#Supported-Data-Types). You receive an error if you use a data type that CloudKit doesn’t support. If you specify `nil`, CloudKit removes any object that the record associates with the key.
- `key`: The key to associate with `object`. Use this key to retrieve the value later. A key must consist of one or more alphanumeric characters and must start with a letter. CloudKit permits the use of underscores, but not spaces. Avoid using a key that matches the name of any property of `CKRecord`.

## Discussion

> **Important**
>
> Don’t call this method directly. The presence of this method is necessary to support subscripting syntax for record objects.

## See Also

### Accessing the Record’s Fields

- [`objectForKey:`](objectforkey_~a8d9dd.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`setObject:forKey:`](setobject_forkey_~124612.md) — Stores an object in the record using the specified key.
- [`allKeys`](allkeys.md) — Returns an array of the record’s keys.
- [`changedKeys`](changedkeys.md) — Returns an array of keys with recent changes to their values.
- [`CKRecordKeyValueSetting`](../ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordCreationDateKey`](../ckrecordcreationdatekey.md) — A key constant that a record uses for its CKRecord.creationDate.
- [`CKRecordCreatorUserRecordIDKey`](../ckrecordcreatoruserrecordidkey.md) — A key constant that a record uses for its CKRecord.creatorUserRecordID.
- [`CKRecordLastModifiedUserRecordIDKey`](../ckrecordlastmodifieduserrecordidkey.md) — A key constant that a record uses for its CKRecord.lastModifiedUserRecordID.
- [`CKRecordModificationDateKey`](../ckrecordmodificationdatekey.md) — A key constant that a record uses for its CKRecord.modificationDate.
- [`CKRecordRecordIDKey`](../ckrecordrecordidkey.md) — A key constant that a record uses for its CKRecord.recordID.
- [`CKRecordParentKey`](../ckrecordparentkey-2kx8l.md) — The key constant that a record uses for its CKRecord.parent.
- [`CKRecordShareKey`](../ckrecordsharekey-rrat.md) — The key constant that a record uses for its CKRecord.share.
