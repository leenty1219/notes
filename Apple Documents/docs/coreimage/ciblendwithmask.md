---
title: "CIBlendWithMask"
path: /documentation/coreimage/ciblendwithmask
url: https://developer.apple.com/documentation/coreimage/ciblendwithmask
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIBlendWithMask

*Protocol*

The properties you use to configure a blend with mask filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIBlendWithMask : CIFilterProtocol
```

## Topics

### Instance Properties

- [`backgroundImage`](ciblendwithmask/backgroundimage.md) — The image to use as a background image.
- [`inputImage`](ciblendwithmask/inputimage.md) — The image to use as a foreground image.
- [`maskImage`](ciblendwithmask/maskimage.md) — A grayscale mask that defines the blend.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`blendWithMask()`](cifilter-swift.class/blendwithmask().md) — Blends two images by using a mask image.

### Protocols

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
- [`CIHighlightShadowAdjust`](cihighlightshadowadjust.md) — The properties you use to configure a highlight-shadow adjust filter.
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
- [`CIMix`](cimix.md) — The properties you use to configure a mix filter.
