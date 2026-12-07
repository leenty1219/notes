---
title: "item(_:allowsAutomaticPitch:)"
path: /documentation/mapkit/mapcameraposition/item(_:allowsautomaticpitch:)
url: https://developer.apple.com/documentation/mapkit/mapcameraposition/item(_:allowsautomaticpitch:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# item(_:allowsAutomaticPitch:)

*Type Method*

Creates a new camera position centered on a map item and automatic pitch selection you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func item(_ item: MKMapItem, allowsAutomaticPitch: Bool = true) -> MapCameraPosition
```

## Parameters

- `item`: The [`MKMapItem`](../mkmapitem.md) to center the map on.
- `allowsAutomaticPitch`: A Boolean value that indicates whether the camera selects a pitch automatically.

## Return Value

Returns a new [`MapCameraPosition`](../mapcameraposition.md).

## See Also

### Creating a camera position

- [`camera(_:)`](camera(__)~87610f.md) — Creates a new camera position from an existing map camera you provide.
- [`rect(_:)`](rect(__)~0e6688.md) — Creates a new camera position with the map boundaries you provide.
- [`region(_:)`](region(__)~e7541c.md) — Creates a new camera position the coordinate region you provide.
- [`userLocation(followsHeading:fallback:)`](userlocation(followsheading_fallback_)~7068ce.md) — Creates a camera position with the specific fallback position and optionally follows the user’s heading.
