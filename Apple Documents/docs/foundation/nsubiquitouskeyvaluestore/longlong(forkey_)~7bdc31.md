---
title: "longLong(forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/longlong(forkey:)
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/longlong(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# longLong(forKey:)

*Instance Method*

Returns the 64-bit integer value associated with the specified key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func longLong(forKey aKey: String) -> Int64
```

## Parameters

- `aKey`: The key to retrieve from the iCloud key-value store.

## Return Value

The integer value associated with `aKey`, or `0` if the key isn’t present.

## Discussion

This method automatically coerces certain types to their equivalent long integer values. The Boolean value `true` becomes `1` and `false` becomes `0`. A floating-point number becomes the greatest integer that’s less than the stored number –– for example, `2.67` becomes `2`. A string that contains a numerical value contains the equivalent integer value — for example, “123” becomes `123`.

## See Also

### Getting values

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation`](dictionaryrepresentation.md) — A dictionary with all of the key-value pairs in the iCloud key-value store.
