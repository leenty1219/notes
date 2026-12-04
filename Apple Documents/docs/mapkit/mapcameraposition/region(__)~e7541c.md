---
title: "region(_:)"
path: /documentation/mapkit/mapcameraposition/region(_:)
url: https://developer.apple.com/documentation/mapkit/mapcameraposition/region(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# region(_:)

*Type Method*

Creates a new camera position the coordinate region you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func region(_ region: MKCoordinateRegion) -> MapCameraPosition
```

## Parameters

- `region`: An [`MKCoordinateRegion`](../mkcoordinateregion.md) that describes the camera boundaries.

## See Also

### Creating a camera position

- [`camera(_:)`](camera(__)~87610f.md) — Creates a new camera position from an existing map camera you provide.
- [`item(_:allowsAutomaticPitch:)`](item(__allowsautomaticpitch_)~239cc9.md) — Creates a new camera position centered on a map item and automatic pitch selection you provide.
- [`rect(_:)`](rect(__)~0e6688.md) — Creates a new camera position with the map boundaries you provide.
- [`userLocation(followsHeading:fallback:)`](userlocation(followsheading_fallback_)~7068ce.md) — Creates a camera position with the specific fallback position and optionally follows the user’s heading.
