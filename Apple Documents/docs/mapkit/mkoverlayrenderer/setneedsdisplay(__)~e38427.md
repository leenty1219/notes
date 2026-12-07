---
title: "setNeedsDisplay(_:)"
path: /documentation/mapkit/mkoverlayrenderer/setneedsdisplay(_:)
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/setneedsdisplay(_:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# setNeedsDisplay(_:)

*Instance Method*

Invalidates the specified portion of the overlay at all zoom scales.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func setNeedsDisplay(_ mapRect: MKMapRect)
```

## Parameters

- `mapRect`: The portion of the overlay to update. Specify this value using a map coordinates.

## Discussion

Marking a rectangle as invalid causes that portion of the overlay to be redrawn during the next update cycle. This method invalidates the overlay regardless of the current zoom scale associated with the map.

## See Also

### Drawing the overlay

- [`canDraw(_:zoomScale:)`](candraw(__zoomscale_)~861415.md) — Returns a Boolean value that indicates whether the overlay view is ready to draw its content.
- [`draw(_:zoomScale:in:)`](draw(__zoomscale_in_)~d71d8b.md) — Draws the overlay’s contents at the specified location on the map.
- [`setNeedsDisplay()`](setneedsdisplay().md) — Invalidates the entire contents of the overlay for all zoom scales.
- [`setNeedsDisplay(_:zoomScale:)`](setneedsdisplay(__zoomscale_)~800bd2.md) — Invalidates the specified portion of the overlay, but only at the specified zoom scale.
