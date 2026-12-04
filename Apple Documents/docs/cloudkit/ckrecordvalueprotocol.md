---
title: "CKRecordValueProtocol"
path: /documentation/cloudkit/ckrecordvalueprotocol
url: https://developer.apple.com/documentation/cloudkit/ckrecordvalueprotocol
kind: protocol
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+"
---

# CKRecordValueProtocol

*Protocol*

A description of a CloudKit record value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+

```swift
protocol CKRecordValueProtocol
```

## Relationships

### Conforming Types

- [`CKAsset`](ckasset.md) — An external file that belongs to a record.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.

## See Also

### Accessing the Record’s Fields

- [`object(forKey:)`](ckrecord/object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-4g91i~df6564.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](ckrecord/setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](ckrecord/allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](ckrecord/changedkeys().md) — Returns an array of keys with recent changes to their values.
- [`makeIterator()`](ckrecord/makeiterator().md) — Returns an iterator of the record’s key-value pairs.
- [`CKRecordKeyValueIterator`](ckrecordkeyvalueiterator.md) — An iterator of the record’s key-value pairs.
- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordValue`](ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.
