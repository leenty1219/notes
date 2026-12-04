---
title: "CKRecordKeyValueIterator"
path: /documentation/cloudkit/ckrecordkeyvalueiterator
url: https://developer.apple.com/documentation/cloudkit/ckrecordkeyvalueiterator
kind: struct
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+"
---

# CKRecordKeyValueIterator

*Structure*

An iterator of the record’s key-value pairs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+

```swift
struct CKRecordKeyValueIterator
```

## Topics

### Iterating Over a Record’s Fields

- [`next()`](ckrecordkeyvalueiterator/next().md) — Advances the iterator and returns the next key-value pair from the record.

## Relationships

### Conforms To

- [`IteratorProtocol`](../swift/iteratorprotocol.md) — A type that supplies the values of a sequence one at a time.

## See Also

### Accessing the Record’s Fields

- [`object(forKey:)`](ckrecord/object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-4g91i~df6564.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](ckrecord/setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](ckrecord/allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](ckrecord/changedkeys().md) — Returns an array of keys with recent changes to their values.
- [`makeIterator()`](ckrecord/makeiterator().md) — Returns an iterator of the record’s key-value pairs.
- [`CKRecordValueProtocol`](ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordValue`](ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.
