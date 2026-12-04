---
title: "dictionaryRepresentation()"
path: /documentation/foundation/userdefaults/dictionaryrepresentation()
url: https://developer.apple.com/documentation/foundation/userdefaults/dictionaryrepresentation()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryRepresentation()

*Instance Method*

Returns a dictionary with the union of all key-value pairs found from all domains.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dictionaryRepresentation() -> [String : Any]
```

## Return Value

A dictionary with the combined set of keys and values from all domains.

## Discussion

Use this method to retrieve a union of the keys and values available to your app. The dictionary contains the data from all of the available domains. If multiple domains contain a value for the same key, the dictionary includes the value from the earliest occurrence of that key and discards the values in subsequent domains.

The values in the dictionary are one of the property list object types, such as [`NSNumber`](../nsnumber.md), [`NSString`](../nsstring.md), [`Data`](../data.md), [`Date`](../date.md), [`NSArray`](../nsarray.md), or [`NSDictionary`](../nsdictionary.md).

## See Also

### Getting the value of a key

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`integer(forKey:)`](integer(forkey_)~5728e6.md) — Returns the integer value associated with the specified key.
- [`float(forKey:)`](float(forkey_)~8df823.md) — Returns the floating-point value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`url(forKey:)`](url(forkey_)~d86ee5.md) — Returns the URL associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`stringArray(forKey:)`](stringarray(forkey_)~108233.md) — Returns the array of strings associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
