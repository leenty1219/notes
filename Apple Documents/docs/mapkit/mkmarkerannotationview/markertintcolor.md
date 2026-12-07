---
title: "markerTintColor"
path: /documentation/mapkit/mkmarkerannotationview/markertintcolor
url: https://developer.apple.com/documentation/mapkit/mkmarkerannotationview/markertintcolor
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+"
---

# markerTintColor

*Instance Property*

The background color of the marker balloon.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+

```swift
@NSCopying var markerTintColor: UIColor? { get set }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
@NSCopying var markerTintColor: NSColor? { get set }
```
*Platforms: macOS*

## Discussion

The default value of this property is `nil`, which applies the standard color that’s appropriate for the current map style.
