---
title: "deltaDistanceAccuracy"
path: /documentation/coremotion/cmodometerdata/deltadistanceaccuracy
url: https://developer.apple.com/documentation/coremotion/cmodometerdata/deltadistanceaccuracy
kind: property
module: Core Motion
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# deltaDistanceAccuracy

*Instance Property*

The accuracy of the change in distance value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
var deltaDistanceAccuracy: CLLocationAccuracy { get }
```

## Discussion

This property measures the accuracy of the [`deltaDistance`](deltadistance.md) property.

## See Also

### Getting the location accuracy

- [`speedAccuracy`](speedaccuracy.md) — The accuracy of the speed value.
- [`verticalAccuracy`](verticalaccuracy.md) — The validity of the altitude values and their estimated uncertainty, measured in meters.
