---
title: "redPinColor()"
path: /documentation/mapkit/mkpinannotationview/redpincolor()
url: https://developer.apple.com/documentation/mapkit/mkpinannotationview/redpincolor()
kind: method
module: MapKit
platforms: "iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)"
---

# redPinColor()

*Type Method*

Returns the standard color for red pins.

**Availability:** iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)

```swift
class func redPinColor() -> UIColor
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
class func redPinColor() -> NSColor
```
*Platforms: macOS*

## Return Value

The red pin color.

## Discussion

The system uses red pins to indicate destination points on the map.

## See Also

### Getting Standard Pin Colors

- [`greenPinColor()`](greenpincolor().md) — Returns the standard color for green pins. *(deprecated)*
- [`purplePinColor()`](purplepincolor().md) — Returns the standard color for purple pins. *(deprecated)*
- [`MKPinAnnotationColor`](../mkpinannotationcolor.md) — The supported colors for pin annotations. *(deprecated)*
