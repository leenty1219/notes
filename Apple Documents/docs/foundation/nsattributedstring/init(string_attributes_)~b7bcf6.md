---
title: "init(string:attributes:)"
path: /documentation/foundation/nsattributedstring/init(string:attributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(string:attributes:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:attributes:)

*Initializer*

Creates an attributed string with the specified text and attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(string str: String, attributes attrs: [NSAttributedString.Key : Any]? = nil)
```

## Parameters

- `str`: The text for the new attributed string.
- `attrs`: The attributes for the new attributed string. This method applies the attributes to the entire string. For a list of attributes that you can include in this dictionary, see [`NSAttributedString.Key`](key.md).

## Discussion

Returns an [`NSAttributedString`](../nsattributedstring.md) object initialized with the characters of `str` and the attributes of `attrs`.

## See Also

### Related Documentation

- [`init(RTF:documentAttributes:)`](init(rtf_documentattributes_)~db6ab8.md) — Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.

### Creating from another string

- [`init(string:)`](init(string_)~61b880.md) — Creates an attributed string with the specified text and no attribute information.
- [`init(attributedString:)`](init(attributedstring_)~4f71b3.md) — Creates a new attributed string from the contents of another attributed string.
