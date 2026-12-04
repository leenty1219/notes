---
title: "init(adaptiveImageGlyph:attributes:)"
path: /documentation/foundation/nsattributedstring/init(adaptiveimageglyph:attributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(adaptiveimageglyph:attributes:)
kind: init
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(adaptiveImageGlyph:attributes:)

*Initializer*

Creates an attributed string with an adaptive image glyph and applies the specified attributes to it.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
convenience init(adaptiveImageGlyph: NSAdaptiveImageGlyph, attributes: [NSAttributedString.Key : Any] = [:])
```

## Parameters

- `adaptiveImageGlyph`: The adaptive image glyph to place in the string. Typically, you get this type from the text input system.
- `attributes`: The attributes to apply to the adaptive image glyph. Specify an empty dictionary to create the string without any extra attributes.

## Return Value

An attributed string containing the adaptive image glyph.

## See Also

### Creating a string with an attachment

- [`init(attachment:)`](init(attachment_)~86e580.md) — Creates an attributed string with an attachment.
- [`init(attachment:attributes:)`](init(attachment_attributes_)~eae96a.md) — Creates an attributed string with an attachment and applies the specified attributes to it.
