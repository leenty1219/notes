---
title: "float(forKey:)"
path: /documentation/foundation/userdefaults/float(forkey:)
url: https://developer.apple.com/documentation/foundation/userdefaults/float(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# float(forKey:)

*Instance Method*

Returns the floating-point value associated with the specified key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func float(forKey defaultName: String) -> Float
```

## Parameters

- `defaultName`: The key to retrieve from the defaults database.

## Return Value

The floating-point value associated with `defaultName`, or `0.0` if the key isn’t present in the defaults database.

## Discussion

This method automatically coerces certain types to their equivalent integer values. The Boolean value `true` becomes `1.0` and `false` becomes `0.0`. An integer becomes the equivalent floating-point number –– for example, `2` becomes `2.0`. A string that contains a numerical value contains the equivalent floating-point value — for example, “123.4” becomes `123.4`.

## See Also

### Getting the value of a key

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`integer(forKey:)`](integer(forkey_)~5728e6.md) — Returns the integer value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`url(forKey:)`](url(forkey_)~d86ee5.md) — Returns the URL associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`stringArray(forKey:)`](stringarray(forkey_)~108233.md) — Returns the array of strings associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation()`](dictionaryrepresentation().md) — Returns a dictionary with the union of all key-value pairs found from all domains.
