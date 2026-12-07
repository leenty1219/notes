---
title: "maxAbsSlope"
path: /documentation/coremotion/cmodometerdata/maxabsslope-96ulr
url: https://developer.apple.com/documentation/coremotion/cmodometerdata/maxabsslope-96ulr
kind: property
module: Core Motion
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# maxAbsSlope

*Instance Property*

The maximum absolute slope at the location toward all directions, measured in degrees.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, strong, readonly, nullable) NSNumber * maxAbsSlope;
```

## Discussion

If the maximum absolute slope is invalid due to low GPS accuracy, this property is [`nil`](../../objectivec/nil-227m0.md).

## See Also

### Getting speed and slope

- [`speed`](speed.md) — The instantaneous velocity of the device, measured in meters per second.
- [`slope`](slope-96hlt.md) — The slope at the location toward the direction of travel, measured in degrees.
