---
title: "CIAreaAverageMaximumRed"
path: /documentation/coreimage/ciareaaveragemaximumred
url: https://developer.apple.com/documentation/coreimage/ciareaaveragemaximumred
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIAreaAverageMaximumRed

*Protocol*

The protocol for the Area Average and Maximum Red filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIAreaAverageMaximumRed : CIAreaReductionFilter
```

## Overview

Calculates the average and maximum red component value for the specified area in an image. The result is returned in the red and green channels of a one pixel image.

## Relationships

### Inherits From

- [`CIAreaReductionFilter`](ciareareductionfilter.md)
- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.
