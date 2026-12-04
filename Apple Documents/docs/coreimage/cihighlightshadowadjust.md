---
title: "CIHighlightShadowAdjust"
path: /documentation/coreimage/cihighlightshadowadjust
url: https://developer.apple.com/documentation/coreimage/cihighlightshadowadjust
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIHighlightShadowAdjust

*Protocol*

The properties you use to configure a highlight-shadow adjust filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIHighlightShadowAdjust : CIFilterProtocol
```

## Topics

### Instance Properties

- [`highlightAmount`](cihighlightshadowadjust/highlightamount.md) — The amount of adjustment to the highlights in the image.
- [`inputImage`](cihighlightshadowadjust/inputimage.md) — The image to use as an input image.
- [`radius`](cihighlightshadowadjust/radius.md) — The shadow highlight radius.
- [`shadowAmount`](cihighlightshadowadjust/shadowamount.md) — The amount of adjustment to the shadows in the image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`highlightShadowAdjust()`](cifilter-swift.class/highlightshadowadjust().md) — Adjusts the highlights of colors to reduce shadows.

### Protocols

- [`CIBlendWithMask`](ciblendwithmask.md) — The properties you use to configure a blend with mask filter.
- [`CIBloom`](cibloom.md) — The properties you use to configure a bloom filter.
- [`CICannyEdgeDetector`](cicannyedgedetector.md)
- [`CIComicEffect`](cicomiceffect.md) — The properties you use to configure a comic effect filter.
- [`CICoreMLModel`](cicoremlmodel.md) — The properties you use to configure a Core ML model filter.
- [`CICrystallize`](cicrystallize.md) — The properties you use to configure a crystalize filter.
- [`CIDepthOfField`](cidepthoffield.md) — The properties you use to configure a depth-of-field filter.
- [`CIEdgeWork`](ciedgework.md) — The properties you use to configure an edge-work filter.
- [`CIEdges`](ciedges.md) — The properties you use to configure an edges filter.
- [`CIGaborGradients`](cigaborgradients.md) — The properties you use to configure a Gabor gradients filter.
- [`CIGloom`](cigloom.md) — The properties you use to configure a gloom filter.
- [`CIHeightFieldFromMask`](ciheightfieldfrommask.md) — The properties you use to configure a height-field-from-mask filter.
- [`CIHexagonalPixellate`](cihexagonalpixellate.md) — The properties you use to configure a hexagonal pixellate filter.
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
- [`CIMix`](cimix.md) — The properties you use to configure a mix filter.
