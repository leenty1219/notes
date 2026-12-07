---
title: "animatesDrop"
path: /documentation/mapkit/mkpinannotationview/animatesdrop
url: https://developer.apple.com/documentation/mapkit/mkpinannotationview/animatesdrop
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 16.0), iPadOS 3.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.9+ (deprecated 13.0), tvOS 9.2+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)"
---

# animatesDrop

*Instance Property*

A Boolean value indicating whether the annotation view is animated onto the screen.

**Availability:** iOS 3.0+ (deprecated 16.0), iPadOS 3.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.9+ (deprecated 13.0), tvOS 9.2+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)

```swift
var animatesDrop: Bool { get set }
```

## Discussion

When this property is [`true`](../../swift/true.md), the map view animates the appearance of pin annotation views by making them appear to drop onto the map at the target point. This animation occurs whenever the view transitions from offscreen to onscreen.

## See Also

### Getting and Setting Attributes

- [`pinTintColor`](pintintcolor.md) — The color of the pin head. *(deprecated)*
- [`pinColor`](pincolor.md) — The color of the pin head. *(deprecated)*
