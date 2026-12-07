---
title: "string(forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/string(forkey:)
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/string(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# string(forKey:)

*Instance Method*

Returns the string associated with the specified key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func string(forKey aKey: String) -> String?
```

## Parameters

- `aKey`: The key to retrieve from the iCloud key-value store.

## Return Value

The string associated with `aKey`, or `nil` if the key isn’t present.

## Discussion

This method automatically coerces certain types to equivalent strings. For example, it converts the integer `123` to the string “123”. If the key is present, but the method can’t use it to create an appropriate string, this method returns `nil`.

## See Also

### Getting values

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`longLong(forKey:)`](longlong(forkey_)~7bdc31.md) — Returns the 64-bit integer value associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation`](dictionaryrepresentation.md) — A dictionary with all of the key-value pairs in the iCloud key-value store.
