---
title: "image"
path: /documentation/mapkit/mkannotationview/image
url: https://developer.apple.com/documentation/mapkit/mkannotationview/image
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# image

*Instance Property*

The image the annotation view displays.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var image: UIImage? { get set }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
var image: NSImage? { get set }
```
*Platforms: macOS*

## Discussion

Assigning a new image to this property also changes the size of the view’s frame so that it matches the width and height of the new image. The position of the view’s frame doesn’t change.

## See Also

### Getting and setting attributes

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether the annotation is in an enabled state.
- [`isHighlighted`](ishighlighted.md) — A Boolean value that indicates whether the map view highlights the annotation view.
- [`annotation`](annotation.md) — The annotation object associated with the view.
- [`centerOffset`](centeroffset.md) — The offset (in points) at which to display the view.
- [`calloutOffset`](calloutoffset.md) — The offset (in points) at which to place the callout.
- [`reuseIdentifier`](reuseidentifier.md) — The string that identifies that the annotation view is reusable.
