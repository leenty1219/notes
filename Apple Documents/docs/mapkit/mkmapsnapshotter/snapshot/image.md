---
title: "image"
path: /documentation/mapkit/mkmapsnapshotter/snapshot/image
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/snapshot/image
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# image

*Instance Property*

The image of the map’s content.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var image: UIImage { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
var image: NSImage { get }
```
*Platforms: macOS*

## Discussion

The image object contains representations appropriate for display on both Retina and standard displays.

## See Also

### Getting the snapshot image

- [`appearance`](appearance.md) — The visual style that MapKit uses when rendering the snapshot.
