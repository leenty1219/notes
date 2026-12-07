---
title: "subscript(_:)"
path: /documentation/cloudkit/ckrecordkeyvaluesetting/subscript(_:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordkeyvaluesetting/subscript(_:)
kind: subscript
module: CloudKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# subscript(_:)

*Instance Subscript*

Returns the object that the record stores for the specified key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
subscript(key: String) -> (any __CKRecordObjCValue)? { get set }
```

## Parameters

- `key`: The string that identifies a field in the record. A key must consist of one or more alphanumeric characters and must start with a letter. CloudKit permits the use of underscores, but not spaces.

## Return Value

The object for the specified key, or `nil` if no such key exists in the record.

## Default Implementations

### CKRecordKeyValueSetting Implementations

- [`subscript(_:)`](subscript(__)-2uqmn~7b8381.md) — Accesses the value for the specified key in the record.
- [`subscript(_:)`](subscript(__)-4f12u~281dc8.md) — Accesses the value for the specified key in the record.

## See Also

### Accessing a Record’s Fields

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](changedkeys().md) — Returns an array of keys with recent changes to their values.
