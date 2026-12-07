---
title: "init(attributedString:)"
path: /documentation/foundation/nsattributedstring/init(attributedstring:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(attributedstring:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(attributedString:)

*Initializer*

Creates a new attributed string from the contents of another attributed string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(attributedString attrStr: NSAttributedString)
```

## Parameters

- `attrStr`: An attributed string.

## Return Value

An [`NSAttributedString`](../nsattributedstring.md) object initialized with the characters and attributes of `attrStr`.

## See Also

### Related Documentation

- [`init(RTF:documentAttributes:)`](init(rtf_documentattributes_)~db6ab8.md) — Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.

### Creating from another string

- [`init(string:)`](init(string_)~61b880.md) — Creates an attributed string with the specified text and no attribute information.
- [`init(string:attributes:)`](init(string_attributes_)~b7bcf6.md) — Creates an attributed string with the specified text and attributes.
