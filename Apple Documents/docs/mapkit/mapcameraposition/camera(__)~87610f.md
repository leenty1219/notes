---
title: "camera(_:)"
path: /documentation/mapkit/mapcameraposition/camera(_:)
url: https://developer.apple.com/documentation/mapkit/mapcameraposition/camera(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# camera(_:)

*Type Method*

Creates a new camera position from an existing map camera you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func camera(_ camera: MapCamera) -> MapCameraPosition
```

## Parameters

- `camera`: The map camera to convert.

## Return Value

Returns a new camera position.

## See Also

### Creating a camera position

- [`item(_:allowsAutomaticPitch:)`](item(__allowsautomaticpitch_)~239cc9.md) — Creates a new camera position centered on a map item and automatic pitch selection you provide.
- [`rect(_:)`](rect(__)~0e6688.md) — Creates a new camera position with the map boundaries you provide.
- [`region(_:)`](region(__)~e7541c.md) — Creates a new camera position the coordinate region you provide.
- [`userLocation(followsHeading:fallback:)`](userlocation(followsheading_fallback_)~7068ce.md) — Creates a camera position with the specific fallback position and optionally follows the user’s heading.
