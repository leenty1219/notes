---
title: "blendMode"
path: /documentation/mapkit/mkoverlayrenderer/blendmode
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/blendmode
kind: property
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+"
---

# blendMode

*Instance Property*

The blend mode to apply to the overlay.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+

```swift
var blendMode: CGBlendMode { get set }
```

## Discussion

Choose the blend mode from one of the possible [`CGBlendMode`](../../coregraphics/cgblendmode.md) enumerations.

## See Also

### Attributes of the overlay

- [`overlay`](overlay.md) — The overlay object containing the data for drawing.
- [`alpha`](alpha.md) — The amount of transparency to apply to the overlay.
- [`contentScaleFactor`](contentscalefactor.md) — The scale factor for drawing the overlay’s content.
