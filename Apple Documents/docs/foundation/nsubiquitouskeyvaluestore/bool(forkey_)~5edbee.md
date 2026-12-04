---
title: "bool(forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/bool(forkey:)
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/bool(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# bool(forKey:)

*Instance Method*

Returns the Boolean value associated with the specified key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func bool(forKey aKey: String) -> Bool
```

## Parameters

- `aKey`: The key to retrieve from the iCloud key-value store.

## Return Value

The Boolean value associated with `aKey`, or `false` if the key isn’t present.

## Discussion

This method automatically coerces certain values to their equivalent Boolean meanings. For example, it coerces the numbers 1 and 1.0, and the strings “true”, “YES”, and “1” to the value `true`.

## See Also

### Getting values

- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`longLong(forKey:)`](longlong(forkey_)~7bdc31.md) — Returns the 64-bit integer value associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation`](dictionaryrepresentation.md) — A dictionary with all of the key-value pairs in the iCloud key-value store.
