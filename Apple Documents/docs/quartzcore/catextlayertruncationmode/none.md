---
title: "none"
path: /documentation/quartzcore/catextlayertruncationmode/none
url: https://developer.apple.com/documentation/quartzcore/catextlayertruncationmode/none
kind: property
module: Core Animation
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# none

*Type Property*

Each line is displayed so that the text is either wrapped or clipped.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
static let none: CATextLayerTruncationMode
```

## Discussion

If the [`isWrapped`](../catextlayer/iswrapped.md) property is [`true`](../../swift/true.md), the text is wrapped to the receiver’s bounds, otherwise the text is clipped to the receiver’s bounds.

## See Also

### Constants

- [`start`](start.md) — Each line is displayed so that the end fits in the container and the missing text is indicated by some kind of ellipsis glyph.
- [`end`](end.md) — Each line is displayed so that the beginning fits in the container and the missing text is indicated by some kind of ellipsis glyph.
- [`middle`](middle.md) — Each line is displayed so that the beginning and end fit in the container and the missing text is indicated by some kind of ellipsis glyph in the middle.
