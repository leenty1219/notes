---
title: "dictionaryRepresentation"
path: /documentation/foundation/nsubiquitouskeyvaluestore/dictionaryrepresentation
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/dictionaryrepresentation
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# dictionaryRepresentation

*Instance Property*

A dictionary with all of the key-value pairs in the iCloud key-value store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
var dictionaryRepresentation: [String : Any] { get }
```

## Discussion

Getting this property retrieves the in-memory copy of the keys and values. If changes to the keys and values are pending, the system fetches those changes from iCloud and updates the dictionary before returning it. To ensure the dictionary contains all recent changes, call [`synchronize()`](synchronize().md) shortly before accessing this property. All of the values in the dictionary are property list object types.

## See Also

### Getting values

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`longLong(forKey:)`](longlong(forkey_)~7bdc31.md) — Returns the 64-bit integer value associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
