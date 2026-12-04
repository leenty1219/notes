---
title: "slope"
path: /documentation/coremotion/cmodometerdata/slope-96hlt
url: https://developer.apple.com/documentation/coremotion/cmodometerdata/slope-96hlt
kind: property
module: Core Motion
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# slope

*Instance Property*

The slope at the location toward the direction of travel, measured in degrees.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, strong, readonly, nullable) NSNumber * slope;
```

## Discussion

If the slope is invalid, this property is [`nil`](../../objectivec/nil-227m0.md).

## See Also

### Getting speed and slope

- [`speed`](speed.md) — The instantaneous velocity of the device, measured in meters per second.
- [`maxAbsSlope`](maxabsslope-96ulr.md) — The maximum absolute slope at the location toward all directions, measured in degrees.
