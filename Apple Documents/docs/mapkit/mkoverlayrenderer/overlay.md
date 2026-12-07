---
title: "overlay"
path: /documentation/mapkit/mkoverlayrenderer/overlay
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/overlay
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# overlay

*Instance Property*

The overlay object containing the data for drawing.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var overlay: any MKOverlay { get }
```

## Discussion

The overlay object contains the coordinate at which to draw the overlay and other information that your app provides.

## See Also

### Attributes of the overlay

- [`alpha`](alpha.md) — The amount of transparency to apply to the overlay.
- [`contentScaleFactor`](contentscalefactor.md) — The scale factor for drawing the overlay’s content.
- [`blendMode`](blendmode.md) — The blend mode to apply to the overlay.
