---
title: "init(string:)"
path: /documentation/foundation/nsattributedstring/init(string:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(string:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:)

*Initializer*

Creates an attributed string with the specified text and no attribute information.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(string str: String)
```

## Parameters

- `str`: The text for the new attributed string.

## Return Value

An [`NSAttributedString`](../nsattributedstring.md) object initialized with the characters of `str` and no attribute information.

## See Also

### Related Documentation

- [`init(RTF:documentAttributes:)`](init(rtf_documentattributes_)~db6ab8.md) — Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.
- [Attributed String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/AttributedStrings/AttributedStrings.html#//apple_ref/doc/uid/10000036i)

### Creating from another string

- [`init(string:attributes:)`](init(string_attributes_)~b7bcf6.md) — Creates an attributed string with the specified text and attributes.
- [`init(attributedString:)`](init(attributedstring_)~4f71b3.md) — Creates a new attributed string from the contents of another attributed string.
