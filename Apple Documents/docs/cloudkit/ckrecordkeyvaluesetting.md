---
title: "CKRecordKeyValueSetting"
path: /documentation/cloudkit/ckrecordkeyvaluesetting
url: https://developer.apple.com/documentation/cloudkit/ckrecordkeyvaluesetting
kind: protocol
module: CloudKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordKeyValueSetting

*Protocol*

A protocol for managing the key-value pairs of a CloudKit record.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
protocol CKRecordKeyValueSetting : NSObjectProtocol
```

## Topics

### Accessing a Record’s Fields

- [`object(forKey:)`](ckrecordkeyvaluesetting/object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecordkeyvaluesetting/subscript(__)~a99b68.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](ckrecordkeyvaluesetting/setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](ckrecordkeyvaluesetting/allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](ckrecordkeyvaluesetting/changedkeys().md) — Returns an array of keys with recent changes to their values.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`CKRecord`](ckrecord.md) — A collection of key-value pairs that store your app’s data.
- [`CKShare`](ckshare.md) — A specialized record type that manages a collection of shared records.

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
- [`CKRecordValueProtocol`](ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CKRecordValue`](ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.
