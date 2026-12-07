---
title: "CIBlurredRoundedRectangleGenerator"
path: /documentation/coreimage/ciblurredroundedrectanglegenerator
url: https://developer.apple.com/documentation/coreimage/ciblurredroundedrectanglegenerator
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIBlurredRoundedRectangleGenerator

*Protocol*

The protocol for the Blurred Rounded Rectangle Generator filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIBlurredRoundedRectangleGenerator : CIFilterProtocol
```

## Overview

Generates a blurred rounded rectangle image with the specified extent, corner radius, blur sigma, and color.

## Topics

### Instance Properties

- [`color`](ciblurredroundedrectanglegenerator/color.md) — A color.
- [`extent`](ciblurredroundedrectanglegenerator/extent.md) — A rectangle that defines the extent of the effect.
- [`radius`](ciblurredroundedrectanglegenerator/radius.md) — The distance from the center of the effect.
- [`sigma`](ciblurredroundedrectanglegenerator/sigma.md) — The sigma for a gaussian blur.
- [`smoothness`](ciblurredroundedrectanglegenerator/smoothness.md) — A value to control the smoothness of the transition between the curved and linear edges of the shape.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
