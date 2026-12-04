---
title: "MKAddressRepresentations.ContextStyle.full"
path: /documentation/mapkit/mkaddressrepresentations/contextstyle/full
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/contextstyle/full
kind: case
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddressRepresentations.ContextStyle.full

*Case*

The value that represents the full context style.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case full
```

## Discussion

The value that tells the framework to include all relevant context. For example, when used with [`cityWithContext(_:)`](../citywithcontext(__)~5a676c.md) MapKit always includes the region name if the device is in that region.

## See Also

### Available context styles

- [`MKAddressRepresentations.ContextStyle.automatic`](automatic.md) — The value that represents the automatic context style.
- [`MKAddressRepresentations.ContextStyle.short`](short.md) — The value that represents the short context style.
