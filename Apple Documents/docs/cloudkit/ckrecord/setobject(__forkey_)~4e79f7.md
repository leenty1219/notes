---
title: "setObject(_:forKey:)"
path: /documentation/cloudkit/ckrecord/setobject(_:forkey:)
url: https://developer.apple.com/documentation/cloudkit/ckrecord/setobject(_:forkey:)
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+"
---

# setObject(_:forKey:)

*Instance Method*

Stores an object in the record using the specified key.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+

```swift
func setObject(_ object: (any __CKRecordObjCValue)?, forKey key: CKRecord.FieldKey)
```

## Parameters

- `object`: The object to store using the specified key. The value you provide must be an instance of one the data types in [Supported Data Types](../ckrecord.md#Supported-Data-Types). You receive an error if you use a data type that CloudKit doesn’t support. If you specify `nil`, CloudKit removes any object that the record associates with the key.
- `key`: The key to associate with `object`. Use this key to retrieve the value later. A key must consist of one or more alphanumeric characters and must start with a letter. CloudKit permits the use of underscores, but not spaces. Avoid using a key that matches the name of any property of `CKRecord`.

## Discussion

If the specified key already exists in the record, CloudKit deletes its previous value and replaces it with the one in the `object` parameter. This change affects only the local copy of the record. You must save the record to the server again before the change becomes available to other clients.

If the type of the `object` parameter differs from the type of the object that’s on the server, you encounter an error when you attempt to save this record to the server. For example, if the current value is an [`NSString`](../../foundation/nsstring.md) object, you receive an error if you change the value to an [`NSNumber`](../../foundation/nsnumber.md) object and save the record.

You access the fields of a `CKRecord` object the same way you access key-value pairs in a dictionary. The `CKRecord` class defines the [`object(forKey:)`](object(forkey_)~d522e8.md) and [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) methods for getting and setting values. It also supports dictionary index notation. The following example shows how to use both techniques to set a `firstName` field and get a `lastName` field from a record:

```swift
// Equivalent ways to set a value.
let record = CKRecord(recordType: "Employee")
record.setObject(NSDate(), forKey: "hiredAt")
record["hiredAt"] = NSDate()
```

## See Also

### Accessing the Record’s Fields

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-4g91i~df6564.md) — Returns the object that the record stores for the specified key.
- [`allKeys()`](allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](changedkeys().md) — Returns an array of keys with recent changes to their values.
- [`makeIterator()`](makeiterator().md) — Returns an iterator of the record’s key-value pairs.
- [`CKRecordKeyValueIterator`](../ckrecordkeyvalueiterator.md) — An iterator of the record’s key-value pairs.
- [`CKRecordValueProtocol`](../ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CKRecordKeyValueSetting`](../ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordValue`](../ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.
