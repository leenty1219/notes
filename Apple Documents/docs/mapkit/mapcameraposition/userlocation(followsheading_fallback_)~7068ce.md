---
title: "userLocation(followsHeading:fallback:)"
path: /documentation/mapkit/mapcameraposition/userlocation(followsheading:fallback:)
url: https://developer.apple.com/documentation/mapkit/mapcameraposition/userlocation(followsheading:fallback:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# userLocation(followsHeading:fallback:)

*Type Method*

Creates a camera position with the specific fallback position and optionally follows the user’s heading.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func userLocation(followsHeading: Bool = false, fallback: MapCameraPosition) -> MapCameraPosition
```

## Parameters

- `followsHeading`: A Boolean value that indicates whether the camera follows the person’s heading.
- `fallback`: A fallback position to use if the map hasn’t resolved the person’s location.

## Return Value

A new [`MapCameraPosition`](../mapcameraposition.md).

## See Also

### Creating a camera position

- [`camera(_:)`](camera(__)~87610f.md) — Creates a new camera position from an existing map camera you provide.
- [`item(_:allowsAutomaticPitch:)`](item(__allowsautomaticpitch_)~239cc9.md) — Creates a new camera position centered on a map item and automatic pitch selection you provide.
- [`rect(_:)`](rect(__)~0e6688.md) — Creates a new camera position with the map boundaries you provide.
- [`region(_:)`](region(__)~e7541c.md) — Creates a new camera position the coordinate region you provide.
