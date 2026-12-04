---
title: "init(attachment:)"
path: /documentation/foundation/nsattributedstring/init(attachment:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(attachment:)
kind: init
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(attachment:)

*Initializer*

Creates an attributed string with an attachment.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(attachment: NSTextAttachment)
```

## Parameters

- `attachment`: The attrachment to place in the string.

## Return Value

An attributed string containing the attachment.

## Discussion

This is a convenience method for creating an attributed string containing an attachment using [`character`](../../appkit/nstextattachment/character.md) as the base character.

## See Also

### Creating a string with an attachment

- [`init(attachment:attributes:)`](init(attachment_attributes_)~eae96a.md) — Creates an attributed string with an attachment and applies the specified attributes to it.
- [`init(adaptiveImageGlyph:attributes:)`](init(adaptiveimageglyph_attributes_)~701bb6.md) — Creates an attributed string with an adaptive image glyph and applies the specified attributes to it.
