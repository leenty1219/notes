---
title: "alignmentMode"
path: /documentation/quartzcore/catextlayer/alignmentmode
url: https://developer.apple.com/documentation/quartzcore/catextlayer/alignmentmode
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# alignmentMode

*Instance Property*

Determines how individual lines of text are horizontally aligned within the receiver’s bounds.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var alignmentMode: CATextLayerAlignmentMode { get set }
```

## Discussion

The possible values are described in [Horizontal alignment modes](../horizontal-alignment-modes.md). Defaults to [`natural`](../catextlayeralignmentmode/natural.md).

## See Also

### Text Alignment and Truncation

- [`isWrapped`](iswrapped.md) — Determines whether the text is wrapped to fit within the receiver’s bounds.
- [`truncationMode`](truncationmode.md) — Determines how the text is truncated to fit within the receiver’s bounds.
