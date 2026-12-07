---
title: "allKeys()"
path: /documentation/cloudkit/ckrecordkeyvaluesetting/allkeys()
url: https://developer.apple.com/documentation/cloudkit/ckrecordkeyvaluesetting/allkeys()
kind: method
module: CloudKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# allKeys()

*Instance Method*

Returns an array of the record’s keys.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func allKeys() -> [String]
```

## Return Value

An array of keys, or an empty array if the record doesn’t contain any keys.

## See Also

### Accessing a Record’s Fields

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`changedKeys()`](changedkeys().md) — Returns an array of keys with recent changes to their values.
