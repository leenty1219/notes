---
title: "description(withLocale:)"
path: /documentation/foundation/nsorderedset/description(withlocale:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/description(withlocale:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# description(withLocale:)

*Instance Method*

Returns a string that represents the contents of the ordered set, formatted as a property list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func description(withLocale locale: Any?) -> String
```

## Parameters

- `locale`: An [`NSLocale`](../nslocale.md) object or an `NSDictionary` object that specifies options used for formatting each of the ordered set’s elements (where recognized). Specify `nil` if you don’t want the elements formatted.

## Return Value

A string that represents the contents of the ordered set, formatted as a property list.

## Discussion

For a description of how locale is applied to each element in the receiving ordered set, see [`description(withLocale:indent:)`](description(withlocale_indent_)~f1fc92.md).

## See Also

### Describing a Set

- [`description`](description.md) — A string that represents the contents of the ordered set, formatted as a property list.
- [`description(withLocale:indent:)`](description(withlocale_indent_)~f1fc92.md) — Returns a string that represents the contents of the ordered set, formatted as a property list.
