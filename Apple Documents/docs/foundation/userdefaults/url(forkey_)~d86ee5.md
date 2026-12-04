---
title: "url(forKey:)"
path: /documentation/foundation/userdefaults/url(forkey:)
url: https://developer.apple.com/documentation/foundation/userdefaults/url(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# url(forKey:)

*Instance Method*

Returns the URL associated with the specified key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func url(forKey defaultName: String) -> URL?
```

## Parameters

- `defaultName`: The key to retrieve from the defaults database.

## Return Value

The URL associated with `defaultName`, or `nil` if the key isn’t present in the defaults database.

## Discussion

This method uses the data for the specified key to create and return a URL type. If the key is present but the method can’t use it to create a URL, this method returns `nil`. If a file URL contains a tilde (~) character in its path, this method replaces the tilde with an expanded path. If you saved a bookmark URL for the key previously, use the [`URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:`](../nsurl/urlbyresolvingbookmarkdata_options_relativetourl_bookmarkdataisstale_error_~fb13d1.md) method to resolve the bookmark data and retrieve an equivalent file URL.

## See Also

### Getting the value of a key

- [`bool(forKey:)`](bool(forkey_)~5edbee.md) — Returns the Boolean value associated with the specified key.
- [`integer(forKey:)`](integer(forkey_)~5728e6.md) — Returns the integer value associated with the specified key.
- [`float(forKey:)`](float(forkey_)~8df823.md) — Returns the floating-point value associated with the specified key.
- [`double(forKey:)`](double(forkey_)~860a53.md) — Returns the double value associated with the specified key.
- [`string(forKey:)`](string(forkey_)~a03452.md) — Returns the string associated with the specified key.
- [`stringArray(forKey:)`](stringarray(forkey_)~108233.md) — Returns the array of strings associated with the specified key.
- [`data(forKey:)`](data(forkey_)~5b1cbb.md) — Returns the data object associated with the specified key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the object associated with the specified key.
- [`array(forKey:)`](array(forkey_)~2290ec.md) — Returns the array associated with the specified key.
- [`dictionary(forKey:)`](dictionary(forkey_)~a6589b.md) — Returns the dictionary object associated with the specified key.
- [`dictionaryRepresentation()`](dictionaryrepresentation().md) — Returns a dictionary with the union of all key-value pairs found from all domains.
