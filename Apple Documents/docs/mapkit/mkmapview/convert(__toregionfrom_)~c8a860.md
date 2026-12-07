---
title: "convert(_:toRegionFrom:)"
path: /documentation/mapkit/mkmapview/convert(_:toregionfrom:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/convert(_:toregionfrom:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# convert(_:toRegionFrom:)

*Instance Method*

Converts a rectangle in the specified view’s coordinate system to a map region.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func convert(_ rect: CGRect, toRegionFrom view: UIView?) -> MKCoordinateRegion
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func convert(_ rect: CGRect, toRegionFrom view: NSView?) -> MKCoordinateRegion
```
*Platforms: macOS*

## Parameters

- `rect`: The rectangle you want to convert.
- `view`: The view that serves as the reference coordinate system for the `rect` parameter.

## Return Value

The map region corresponding to the specified view rectangle.

## See Also

### Converting map coordinates

- [`convert(_:toPointTo:)`](convert(__topointto_)~56f5a9.md) — Converts a map coordinate to a point in the specified view.
- [`convert(_:toCoordinateFrom:)`](convert(__tocoordinatefrom_)~83cebc.md) — Converts a point in the specified view’s coordinate system to a map coordinate.
- [`convert(_:toRectTo:)`](convert(__torectto_)~76d43f.md) — Converts a map region to a rectangle in the specified view.
