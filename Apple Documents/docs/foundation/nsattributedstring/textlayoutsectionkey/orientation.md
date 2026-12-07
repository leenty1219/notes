---
title: "orientation"
path: /documentation/foundation/nsattributedstring/textlayoutsectionkey/orientation
url: https://developer.apple.com/documentation/foundation/nsattributedstring/textlayoutsectionkey/orientation
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orientation

*Type Property*

The orientation of the text.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let orientation: NSAttributedString.TextLayoutSectionKey
```

## Discussion

An [`NSNumber`](../../nsnumber.md) object containing an [`NSLayoutManager.TextLayoutOrientation`](../../../appkit/nslayoutmanager/textlayoutorientation.md) value. The default value is [`NSLayoutManager.TextLayoutOrientation.horizontal`](../../../appkit/nslayoutmanager/textlayoutorientation/horizontal.md).

## See Also

### Getting keys for text layouts

- [`range`](range.md) — The character range.
