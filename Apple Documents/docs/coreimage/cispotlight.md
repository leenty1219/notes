---
title: "CISpotLight"
path: /documentation/coreimage/cispotlight
url: https://developer.apple.com/documentation/coreimage/cispotlight
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CISpotLight

*Protocol*

The properties you use to configure a spotlight filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CISpotLight : CIFilterProtocol
```

## Topics

### Instance Properties

- [`brightness`](cispotlight/brightness.md) — The brightness of the spotlight.
- [`color`](cispotlight/color.md) — The color of the spotlight.
- [`concentration`](cispotlight/concentration.md) — The size of the spotlight.
- [`inputImage`](cispotlight/inputimage.md) — The image to use as an input image.
- [`lightPointsAt`](cispotlight/lightpointsat.md) — The x and y position that the spotlight points at.
- [`lightPosition`](cispotlight/lightposition.md) — The x and y position of the spotlight.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`spotLight()`](cifilter-swift.class/spotlight().md) — Highlights a definined area of the image.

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
- [`CIHighlightShadowAdjust`](cihighlightshadowadjust.md) — The properties you use to configure a highlight-shadow adjust filter.
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
