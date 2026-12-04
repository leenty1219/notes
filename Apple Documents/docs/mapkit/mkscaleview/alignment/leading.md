---
title: "MKScaleView.Alignment.leading"
path: /documentation/mapkit/mkscaleview/alignment/leading
url: https://developer.apple.com/documentation/mapkit/mkscaleview/alignment/leading
kind: case
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+"
---

# MKScaleView.Alignment.leading

*Case*

Scale measurements begin at the leading edge of the view.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+

```swift
case leading
```

## Discussion

This value causes the scale view to place the value `0` at the leading edge of the view. The scale view places the distance representing the current scale of the map at the trailing edge of the view.

## See Also

### Alignment options

- [`MKScaleView.Alignment.trailing`](trailing.md) — Scale measurements begin at the trailing edge of the view.
- [`MKScaleView.Alignment.center`](center.md) — Scale measurements appear horizontally centered within the view.
