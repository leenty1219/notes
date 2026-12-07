---
title: "CISignedDistanceGradientFromRedMask"
path: /documentation/coreimage/cisigneddistancegradientfromredmask
url: https://developer.apple.com/documentation/coreimage/cisigneddistancegradientfromredmask
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CISignedDistanceGradientFromRedMask

*Protocol*

The protocol for the Signed Distance Gradient From Red Mask filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CISignedDistanceGradientFromRedMask : CIFilterProtocol
```

## Overview

Produces an infinite image where the red channel contains the distance in pixels from each pixel to the mask.

## Topics

### Instance Properties

- [`inputImage`](cisigneddistancegradientfromredmask/inputimage.md) — The input image whose red channel defines a mask. If the red channel pixel value is greater than 0.5 then the point is considered in the mask and output pixel will be a value between zero and negative one. Otherwise the output pixel will...
- [`maximumDistance`](cisigneddistancegradientfromredmask/maximumdistance.md) — Determines the maximum distance to the mask that can be measured. Distances between zero and the maximum will be normalized to negative one and one.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
