---
title: "fourfoldTranslatedTile()"
path: /documentation/coreimage/cifilter-swift.class/fourfoldtranslatedtile()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/fourfoldtranslatedtile()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# fourfoldTranslatedTile()

*Type Method*

Creates a tiled image by applying four translation operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func fourfoldTranslatedTile() -> any CIFilter & CIFourfoldTranslatedTile
```

## Return Value

The tiled image.

## Discussion

This method applies the four-fold translated tile filter to an image. The effect produces a four-way tiled image by applying four translation operations. Translation operations map the position of each element in the photo to a new position in the output image.

The four-fold translated tile filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`center`**: A set of coordinates marking the center of the image as a [`CGPoint`](../../corefoundation/cgpoint.md). This controls the source of the tile contents.
- **`angle`**: A `float` representing the direction of the tiled patten, in radians as an [`NSNumber`](../../foundation/nsnumber.md).
- **`width`**: A `float` representing the set width of each tile as an [`NSNumber`](../../foundation/nsnumber.md).
- **`acuteAngle`**: A `float` representing the primary angle for the repeating translated tile as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that performs a four-fold translated tile operation on the image:

```swift
func fourFoldTranslated(inputImage: CIImage) -> CIImage {
    let fourFoldTranslatedTile = CIFilter.fourfoldTranslatedTile()
    fourFoldTranslatedTile.inputImage = inputImage
    fourFoldTranslatedTile.center = CGPoint(x: inputImage.extent.midX, y: inputImage.extent.midY)
    fourFoldTranslatedTile.angle = 1
    fourFoldTranslatedTile.width = 400
    fourFoldTranslatedTile.acuteAngle = 1
    return fourFoldTranslatedTile.outputImage!.cropped(to: inputImage.extent)
}
```

![Two photographs of a bouquet of multiple colorful flowers. The photo on the left is up close with good lighting and focus. In the photo on the right, a four-fold translate tile filter is applied, resulting in a rotated and tiled diamond pattern. The source for each tile is the center region of the left image.](https://developer.apple.com/images/com.apple.coreimage/media-4333629@2x.png)

## See Also

### Filters

- [`affineClamp()`](affineclamp().md) — Performs a transform on the image and extends the image edges to infinity.
- [`affineTile()`](affinetile().md) — Performs a transform on the image and tiles the result.
- [`eightfoldReflectedTile()`](eightfoldreflectedtile().md) — Creates an eight-way reflected pattern.
- [`fourfoldReflectedTile()`](fourfoldreflectedtile().md) — Creates a four-way reflected pattern.
- [`fourfoldRotatedTile()`](fourfoldrotatedtile().md) — Creates a tiled image by rotating a tile in increments of 90 degrees.
- [`glideReflectedTile()`](glidereflectedtile().md) — Tiles an image by rotating and reflecting a tile from the image.
- [`kaleidoscope()`](kaleidoscope().md) — Creates a 12-way kaleidoscopic image from an image.
- [`opTile()`](optile().md) — Produces an effect that mimics a style of visual art that uses optical illusions.
- [`parallelogramTile()`](parallelogramtile().md) — Warps the image to create a parallelogram and tiles the result.
- [`perspectiveTile()`](perspectivetile().md) — Tiles an image by adjusting the perspective of the image.
- [`sixfoldReflectedTile()`](sixfoldreflectedtile().md) — Produces a tiled image from a source image by applying a six-way reflected symmetry.
- [`sixfoldRotatedTile()`](sixfoldrotatedtile().md) — Creates a tiled image by rotating in increments of 60 degrees.
- [`triangleKaleidoscope()`](trianglekaleidoscope().md) — Create a triangular kaleidoscope effect and then tiles the result.
- [`triangleTile()`](triangletile().md) — Tiles a triangular area of an image.
- [`twelvefoldReflectedTile()`](twelvefoldreflectedtile().md) — Creates a tiled image by rotating in increments of 30 degrees.
