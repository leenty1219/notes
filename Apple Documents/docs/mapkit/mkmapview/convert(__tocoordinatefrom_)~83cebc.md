---
title: "convert(_:toCoordinateFrom:)"
path: /documentation/mapkit/mkmapview/convert(_:tocoordinatefrom:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/convert(_:tocoordinatefrom:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# convert(_:toCoordinateFrom:)

*Instance Method*

Converts a point in the specified view’s coordinate system to a map coordinate.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func convert(_ point: CGPoint, toCoordinateFrom view: UIView?) -> CLLocationCoordinate2D
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func convert(_ point: CGPoint, toCoordinateFrom view: NSView?) -> CLLocationCoordinate2D
```
*Platforms: macOS*

## Parameters

- `point`: The point you want to convert.
- `view`: The view that serves as the reference coordinate system for the `point` parameter.

## Return Value

The map coordinate at the specified point.

## See Also

### Converting map coordinates

- [`convert(_:toPointTo:)`](convert(__topointto_)~56f5a9.md) — Converts a map coordinate to a point in the specified view.
- [`convert(_:toRectTo:)`](convert(__torectto_)~76d43f.md) — Converts a map region to a rectangle in the specified view.
- [`convert(_:toRegionFrom:)`](convert(__toregionfrom_)~c8a860.md) — Converts a rectangle in the specified view’s coordinate system to a map region.
