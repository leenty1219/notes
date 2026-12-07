---
title: "MKScaleView.Alignment.trailing"
path: /documentation/mapkit/mkscaleview/alignment/trailing
url: https://developer.apple.com/documentation/mapkit/mkscaleview/alignment/trailing
kind: case
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+"
---

# MKScaleView.Alignment.trailing

*Case*

Scale measurements begin at the trailing edge of the view.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+

```swift
case trailing
```

## Discussion

This value causes the scale view to place the value `0` at the trailing edge of the view. The scale places the distance representing the current scale of the map at the leading edge of the view.

## See Also

### Alignment options

- [`MKScaleView.Alignment.leading`](leading.md) — Scale measurements begin at the leading edge of the view.
- [`MKScaleView.Alignment.center`](center.md) — Scale measurements appear horizontally centered within the view.
