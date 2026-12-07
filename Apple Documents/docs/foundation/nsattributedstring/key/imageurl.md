---
title: "imageURL"
path: /documentation/foundation/nsattributedstring/key/imageurl
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/imageurl
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# imageURL

*Type Property*

The URL for an image in Markdown text.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let imageURL: NSAttributedString.Key
```

## Discussion

The value of this key is an [`NSURL`](../../nsurl.md) with the link to the image.

## See Also

### Getting Markdown attribute keys

- [`inlinePresentationIntent`](inlinepresentationintent.md) — An attribute that provides details for an inline Markdown element.
- [`presentationIntentAttributeName`](presentationintentattributename.md) — An attribute that provides details for a block-level Markdown element.
- [`markdownSourcePosition`](markdownsourceposition.md) — The position in a Markdown source string corresponding to some attributed text.
- [`alternateDescription`](alternatedescription.md) — An alternate description for a URL or image.
