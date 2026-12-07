---
title: "inlinePresentationIntent"
path: /documentation/foundation/nsattributedstring/key/inlinepresentationintent
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/inlinepresentationintent
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# inlinePresentationIntent

*Type Property*

An attribute that provides details for an inline Markdown element.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let inlinePresentationIntent: NSAttributedString.Key
```

## Discussion

The value of this key is an [`NSNumber`](../../nsnumber.md) that contains a value from the [`InlinePresentationIntent`](../../inlinepresentationintent.md) type. This value indicates the Markdown formatting to apply to the range of text.

The system provides default visual treatments for ranges of text with this attribute. To replace the default visual treatment, remove this attribute and replace it with the formatting options you want.

## See Also

### Getting Markdown attribute keys

- [`presentationIntentAttributeName`](presentationintentattributename.md) — An attribute that provides details for a block-level Markdown element.
- [`markdownSourcePosition`](markdownsourceposition.md) — The position in a Markdown source string corresponding to some attributed text.
- [`alternateDescription`](alternatedescription.md) — An alternate description for a URL or image.
- [`imageURL`](imageurl.md) — The URL for an image in Markdown text.
