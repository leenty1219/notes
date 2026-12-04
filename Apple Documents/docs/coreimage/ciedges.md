---
title: "CIEdges"
path: /documentation/coreimage/ciedges
url: https://developer.apple.com/documentation/coreimage/ciedges
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIEdges

*Protocol*

The properties you use to configure an edges filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIEdges : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciedges/inputimage.md) — The image to use as an input image.
- [`intensity`](ciedges/intensity.md) — The intensity of the edges.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`edges()`](cifilter-swift.class/edges().md) — Hilghlights edges of objects found within an image.

### Protocols

- [`CIBlendWithMask`](ciblendwithmask.md) — The properties you use to configure a blend with mask filter.
- [`CIBloom`](cibloom.md) — The properties you use to configure a bloom filter.
- [`CICannyEdgeDetector`](cicannyedgedetector.md)
- [`CIComicEffect`](cicomiceffect.md) — The properties you use to configure a comic effect filter.
- [`CICoreMLModel`](cicoremlmodel.md) — The properties you use to configure a Core ML model filter.
- [`CICrystallize`](cicrystallize.md) — The properties you use to configure a crystalize filter.
- [`CIDepthOfField`](cidepthoffield.md) — The properties you use to configure a depth-of-field filter.
- [`CIEdgeWork`](ciedgework.md) — The properties you use to configure an edge-work filter.
- [`CIGaborGradients`](cigaborgradients.md) — The properties you use to configure a Gabor gradients filter.
- [`CIGloom`](cigloom.md) — The properties you use to configure a gloom filter.
- [`CIHeightFieldFromMask`](ciheightfieldfrommask.md) — The properties you use to configure a height-field-from-mask filter.
- [`CIHexagonalPixellate`](cihexagonalpixellate.md) — The properties you use to configure a hexagonal pixellate filter.
- [`CIHighlightShadowAdjust`](cihighlightshadowadjust.md) — The properties you use to configure a highlight-shadow adjust filter.
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
- [`CIMix`](cimix.md) — The properties you use to configure a mix filter.
