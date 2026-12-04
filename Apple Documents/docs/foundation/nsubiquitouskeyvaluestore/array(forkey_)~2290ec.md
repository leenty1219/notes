---
title: "array(forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/array(forkey:)
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/array(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# array(forKey:)

*Instance Method*

Returns the array associated with the specified key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func array(forKey aKey: String) -> [Any]?
```

## Parameters

- `aKey`: The key to retrieve from the iCloud key-value store.

## Return Value

The array associated with `aKey`, or `nil` if the key isn’t present. This method also returns `nil` if the retrieved value isn’t an array.

## See Also

### Getting values

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`longLong(forKey:)`](longlong(forkey_)~7bdc31.md) — Returns the 64-bit integer value associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation`](dictionaryrepresentation.md) — A dictionary with all of the key-value pairs in the iCloud key-value store.
