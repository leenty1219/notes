---
title: "description(withLocale:)"
path: /documentation/foundation/nsarray/description(withlocale:)
url: https://developer.apple.com/documentation/foundation/nsarray/description(withlocale:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# description(withLocale:)

*Instance Method*

Returns a string that represents the contents of the array, formatted as a property list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func description(withLocale locale: Any?) -> String
```

## Parameters

- `locale`: An `NSLocale` object or an `NSDictionary` object that specifies options used for formatting each of the array’s elements (where recognized). Specify `nil` if you don’t want the elements formatted.

## Return Value

A string that represents the contents of the array, formatted as a property list.

## Discussion

For a description of how `locale` is applied to each element in the receiving array, see [`description(withLocale:indent:)`](description(withlocale_indent_)~f1fc92.md).

## See Also

### Creating a Description

- [`description`](description.md) — A string that represents the contents of the array, formatted as a property list.
- [`description(withLocale:indent:)`](description(withlocale_indent_)~f1fc92.md) — Returns a string that represents the contents of the array, formatted as a property list.
