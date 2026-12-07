---
title: "fallbackPosition"
path: /documentation/mapkit/mapcameraposition/fallbackposition
url: https://developer.apple.com/documentation/mapkit/mapcameraposition/fallbackposition
kind: property
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# fallbackPosition

*Instance Property*

The position to use if the framework hasn’t resolved the person’s location.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
var fallbackPosition: MapCameraPosition? { get }
```

## See Also

### Information about camera position and framing

- [`automatic`](automatic.md) — The position that frames the map’s content.
- [`allowsAutomaticPitch`](allowsautomaticpitch.md) — The setting that allows the map’s camera to automatically set the pitch when framing the item.
- [`camera`](camera.md) — A map camera that defines the camera positioning.
- [`item`](item.md) — The item the map is framing.
- [`positionedByUser`](positionedbyuser.md) — A Boolean value that indicates whether the person specified the camera position by interacting with the map.
- [`rect`](rect.md) — The position that frames the given map rectangle.
- [`region`](region.md) — The coordinate region to frame.
