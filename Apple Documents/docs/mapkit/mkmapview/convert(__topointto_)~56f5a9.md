---
title: "convert(_:toPointTo:)"
path: /documentation/mapkit/mkmapview/convert(_:topointto:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/convert(_:topointto:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# convert(_:toPointTo:)

*Instance Method*

Converts a map coordinate to a point in the specified view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func convert(_ coordinate: CLLocationCoordinate2D, toPointTo view: UIView?) -> CGPoint
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func convert(_ coordinate: CLLocationCoordinate2D, toPointTo view: NSView?) -> CGPoint
```
*Platforms: macOS*

## Parameters

- `coordinate`: The map coordinate that you want to find the corresponding point for.
- `view`: The view where you want to locate the specified map coordinate. If this parameter is `nil`, the method specifies the returned point in the window’s coordinate system. If `view` isn’t `nil`, the point belongs to the same window as the map view.

## Return Value

The point (in the appropriate view or window coordinate system) corresponding to the specified latitude and longitude value.

## See Also

### Converting map coordinates

- [`convert(_:toCoordinateFrom:)`](convert(__tocoordinatefrom_)~83cebc.md) — Converts a point in the specified view’s coordinate system to a map coordinate.
- [`convert(_:toRectTo:)`](convert(__torectto_)~76d43f.md) — Converts a map region to a rectangle in the specified view.
- [`convert(_:toRegionFrom:)`](convert(__toregionfrom_)~c8a860.md) — Converts a rectangle in the specified view’s coordinate system to a map region.
