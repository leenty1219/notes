---
title: "convert(_:toRectTo:)"
path: /documentation/mapkit/mkmapview/convert(_:torectto:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/convert(_:torectto:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# convert(_:toRectTo:)

*Instance Method*

Converts a map region to a rectangle in the specified view.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func convert(_ region: MKCoordinateRegion, toRectTo view: UIView?) -> CGRect
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func convert(_ region: MKCoordinateRegion, toRectTo view: NSView?) -> CGRect
```
*Platforms: macOS*

## Parameters

- `region`: The map region that you want to find the corresponding view rectangle for.
- `view`: The view where you want to locate the specified map region. If this parameter is `nil`, the method specifies the returned rectangle in the window’s coordinate system. If `view` isn’t `nil`, the rectangle belongs to the same window as the map view.

## Return Value

The rectangle corresponding to the specified map region.

## See Also

### Converting map coordinates

- [`convert(_:toPointTo:)`](convert(__topointto_)~56f5a9.md) — Converts a map coordinate to a point in the specified view.
- [`convert(_:toCoordinateFrom:)`](convert(__tocoordinatefrom_)~83cebc.md) — Converts a point in the specified view’s coordinate system to a map coordinate.
- [`convert(_:toRegionFrom:)`](convert(__toregionfrom_)~c8a860.md) — Converts a rectangle in the specified view’s coordinate system to a map region.
