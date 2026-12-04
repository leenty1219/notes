---
title: "string(forKey:)"
path: /documentation/foundation/userdefaults/string(forkey:)
url: https://developer.apple.com/documentation/foundation/userdefaults/string(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(forKey:)

*Instance Method*

Returns the string associated with the specified key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(forKey defaultName: String) -> String?
```

## Parameters

- `defaultName`: The key to retrieve from the defaults database.

## Return Value

The string associated with `defaultName`, or `nil` if the key isn’t present in the defaults database.

## Discussion

This method automatically coerces certain types to equivalent strings. For example, it converts the integer `123` to the string “123”. If the key is present, but the method can’t use it to create an appropriate string, this method returns `nil`.

This returned string is immutable, even if you originally set the key to a mutable string.

## See Also

### Getting the value of a key

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`integer(forKey:)`](integer(forkey_)~5728e6.md) — Returns the integer value associated with the specified key.
- [`float(forKey:)`](float(forkey_)~8df823.md) — Returns the floating-point value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`url(forKey:)`](url(forkey_)~d86ee5.md) — Returns the URL associated with the specified key.
- [`stringArray(forKey:)`](stringarray(forkey_)~108233.md) — Returns the array of strings associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation()`](dictionaryrepresentation().md) — Returns a dictionary with the union of all key-value pairs found from all domains.
