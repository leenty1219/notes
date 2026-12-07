---
title: "attachment"
path: /documentation/foundation/nsattributedstring/key/attachment
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/attachment
kind: property
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attachment

*Type Property*

The attachment for the text.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let attachment: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSTextAttachment`](../../../appkit/nstextattachment.md) object. The default value of this property is `nil`, indicating no attachment.

## See Also

### Getting attachment attribute keys

- [`adaptiveImageGlyph`](adaptiveimageglyph.md) — The adaptive image glyph for the text.
