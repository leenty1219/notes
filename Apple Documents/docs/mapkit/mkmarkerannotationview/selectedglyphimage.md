---
title: "selectedGlyphImage"
path: /documentation/mapkit/mkmarkerannotationview/selectedglyphimage
url: https://developer.apple.com/documentation/mapkit/mkmarkerannotationview/selectedglyphimage
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+"
---

# selectedGlyphImage

*Instance Property*

An image to display when the user selects the marker.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+

```swift
@NSCopying var selectedGlyphImage: UIImage? { get set }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
@NSCopying var selectedGlyphImage: NSImage? { get set }
```
*Platforms: macOS*

## Discussion

MapKit displays the glyph image when the marker is in the selected state. If you specify an image for this property, you should also specify an image in the [`glyphImage`](glyphimage.md) property.

Create glyph images as template images so that MapKit can apply the glyph tint color to the image. Set the size of this image to 40 by 40 points on iOS and 60 by 40 points on tvOS. MapKit scales images that are larger or smaller than those sizes.

## See Also

### Setting the Marker Content

- [`glyphText`](glyphtext.md) — The text to display in the marker balloon.
- [`glyphImage`](glyphimage.md) — An image to display in the marker balloon.
- [`glyphTintColor`](glyphtintcolor.md) — The color to apply to the glyph text or image.
