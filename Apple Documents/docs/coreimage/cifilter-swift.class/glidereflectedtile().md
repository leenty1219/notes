---
title: "glideReflectedTile()"
path: /documentation/coreimage/cifilter-swift.class/glidereflectedtile()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/glidereflectedtile()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# glideReflectedTile()

*Type Method*

Tiles an image by rotating and reflecting a tile from the image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func glideReflectedTile() -> any CIFilter & CIGlideReflectedTile
```

## Return Value

The tiled image.

## Discussion

This method applies the glide reflected tile filter to an image. The effect produces a tiled image by rotating and reflecting a tile from the input image.

The glide reflected tile filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`center`**: A set of coordinates marking the center of the image as a [`CGPoint`](../../corefoundation/cgpoint.md).
- **`angle`**: A `float` representing the direction of distortion, in radians as an [`NSNumber`](../../foundation/nsnumber.md).
- **`width`**: A `float` representing the set width of each tile as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in flipping the image and then tiling the result:

```swift
func glideReflected(inputImage: CIImage) -> CIImage {
    let glideReflectedTile = CIFilter.glideReflectedTile()
    glideReflectedTile.inputImage = inputImage
    glideReflectedTile.center = CGPoint(x: 150, y: 150)
    glideReflectedTile.angle = 10
    glideReflectedTile.width = 10
    return glideReflectedTile.outputImage!
}
```

![Two photographs of a bouquet of multiple colorful flowers photographed up close with good lighting and focus. In the photo on the right, a glide reflected tile filter is applied, resulting in a portion of the image containing purple, white and pink petals becoming tiled with every other tile reflected.](https://developer.apple.com/images/com.apple.coreimage/media-3599883@2x.png)

## See Also

### Filters

- [`affineClamp()`](affineclamp().md) — Performs a transform on the image and extends the image edges to infinity.
- [`affineTile()`](affinetile().md) — Performs a transform on the image and tiles the result.
- [`eightfoldReflectedTile()`](eightfoldreflectedtile().md) — Creates an eight-way reflected pattern.
- [`fourfoldReflectedTile()`](fourfoldreflectedtile().md) — Creates a four-way reflected pattern.
- [`fourfoldRotatedTile()`](fourfoldrotatedtile().md) — Creates a tiled image by rotating a tile in increments of 90 degrees.
- [`fourfoldTranslatedTile()`](fourfoldtranslatedtile().md) — Creates a tiled image by applying four translation operations.
- [`kaleidoscope()`](kaleidoscope().md) — Creates a 12-way kaleidoscopic image from an image.
- [`opTile()`](optile().md) — Produces an effect that mimics a style of visual art that uses optical illusions.
- [`parallelogramTile()`](parallelogramtile().md) — Warps the image to create a parallelogram and tiles the result.
- [`perspectiveTile()`](perspectivetile().md) — Tiles an image by adjusting the perspective of the image.
- [`sixfoldReflectedTile()`](sixfoldreflectedtile().md) — Produces a tiled image from a source image by applying a six-way reflected symmetry.
- [`sixfoldRotatedTile()`](sixfoldrotatedtile().md) — Creates a tiled image by rotating in increments of 60 degrees.
- [`triangleKaleidoscope()`](trianglekaleidoscope().md) — Create a triangular kaleidoscope effect and then tiles the result.
- [`triangleTile()`](triangletile().md) — Tiles a triangular area of an image.
- [`twelvefoldReflectedTile()`](twelvefoldreflectedtile().md) — Creates a tiled image by rotating in increments of 30 degrees.
