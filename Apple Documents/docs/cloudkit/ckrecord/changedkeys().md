---
title: "changedKeys()"
path: /documentation/cloudkit/ckrecord/changedkeys()
url: https://developer.apple.com/documentation/cloudkit/ckrecord/changedkeys()
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+"
---

# changedKeys()

*Instance Method*

Returns an array of keys with recent changes to their values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+

```swift
func changedKeys() -> [CKRecord.FieldKey]
```

## Return Value

An array of keys with changed values since downloading or saving the record. If there aren’t any changed keys, this method returns an empty array.

## See Also

### Accessing the Record’s Fields

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)-4g91i~df6564.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](allkeys().md) — Returns an array of the record’s keys.
- [`makeIterator()`](makeiterator().md) — Returns an iterator of the record’s key-value pairs.
- [`CKRecordKeyValueIterator`](../ckrecordkeyvalueiterator.md) — An iterator of the record’s key-value pairs.
- [`CKRecordValueProtocol`](../ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CKRecordKeyValueSetting`](../ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordValue`](../ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.
