---
title: "init(attachment:attributes:)"
path: /documentation/foundation/nsattributedstring/init(attachment:attributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(attachment:attributes:)
kind: init
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(attachment:attributes:)

*Initializer*

Creates an attributed string with an attachment and applies the specified attributes to it.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
convenience init(attachment: NSTextAttachment, attributes: [NSAttributedString.Key : Any] = [:])
```

## Parameters

- `attachment`: The attrachment to place in the string.
- `attributes`: The attributes to apply to the attachment. Specify an empty dictionary to create the string without any extra attributes.

## Return Value

An attributed string containing the attachment.

## See Also

### Creating a string with an attachment

- [`init(attachment:)`](init(attachment_)~86e580.md) — Creates an attributed string with an attachment.
- [`init(adaptiveImageGlyph:attributes:)`](init(adaptiveimageglyph_attributes_)~701bb6.md) — Creates an attributed string with an adaptive image glyph and applies the specified attributes to it.
