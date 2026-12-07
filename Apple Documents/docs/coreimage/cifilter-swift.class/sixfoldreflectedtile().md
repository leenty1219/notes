---
title: "sixfoldReflectedTile()"
path: /documentation/coreimage/cifilter-swift.class/sixfoldreflectedtile()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/sixfoldreflectedtile()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# sixfoldReflectedTile()

*Type Method*

Produces a tiled image from a source image by applying a six-way reflected symmetry.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func sixfoldReflectedTile() -> any CIFilter & CISixfoldReflectedTile
```

## Return Value

The tiled image.

## Discussion

This filter produces a tiled image from a source image by applying a six-way reflected symmetry.

The six-fold reflected tile filter uses the following properties:

- **`inputImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`center`**: A set of coordinates marking the center of the image as a [`CGPoint`](../../corefoundation/cgpoint.md).
- **`angle`**: A `float` representing the direction of distortion , in radians as an [`NSNumber`](../../foundation/nsnumber.md).
- **`width`**: A `float` representing the set width of each tile as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that results in a six-fold pattern repeated and angled for distortion:

```swift
func sixFoldReflected(inputImage: CIImage) -> CIImage {
    let sixFoldReflectedTile = CIFilter.sixfoldReflectedTile()
    sixFoldReflectedTile.inputImage = inputImage
    sixFoldReflectedTile.center = CGPoint(x: 150, y: 150)
    sixFoldReflectedTile.angle = 0
    sixFoldReflectedTile.width = 100
    return sixFoldReflectedTile.outputImage!
}
```

![Two photographs. The photo on the left is of a bouquet of colorful flowers up close with good lighting and focus. In the photo on the right, a six-fold reflected tile filter is applied, resulting in triangles, each with a portion of the image containing white and purple petals, tiled throughout the entire photo.](https://developer.apple.com/images/com.apple.coreimage/media-3599882@2x.png)

## See Also

### Filters

- [`affineClamp()`](affineclamp().md) — Performs a transform on the image and extends the image edges to infinity.
- [`affineTile()`](affinetile().md) — Performs a transform on the image and tiles the result.
- [`eightfoldReflectedTile()`](eightfoldreflectedtile().md) — Creates an eight-way reflected pattern.
- [`fourfoldReflectedTile()`](fourfoldreflectedtile().md) — Creates a four-way reflected pattern.
- [`fourfoldRotatedTile()`](fourfoldrotatedtile().md) — Creates a tiled image by rotating a tile in increments of 90 degrees.
- [`fourfoldTranslatedTile()`](fourfoldtranslatedtile().md) — Creates a tiled image by applying four translation operations.
- [`glideReflectedTile()`](glidereflectedtile().md) — Tiles an image by rotating and reflecting a tile from the image.
- [`kaleidoscope()`](kaleidoscope().md) — Creates a 12-way kaleidoscopic image from an image.
- [`opTile()`](optile().md) — Produces an effect that mimics a style of visual art that uses optical illusions.
- [`parallelogramTile()`](parallelogramtile().md) — Warps the image to create a parallelogram and tiles the result.
- [`perspectiveTile()`](perspectivetile().md) — Tiles an image by adjusting the perspective of the image.
- [`sixfoldRotatedTile()`](sixfoldrotatedtile().md) — Creates a tiled image by rotating in increments of 60 degrees.
- [`triangleKaleidoscope()`](trianglekaleidoscope().md) — Create a triangular kaleidoscope effect and then tiles the result.
- [`triangleTile()`](triangletile().md) — Tiles a triangular area of an image.
- [`twelvefoldReflectedTile()`](twelvefoldreflectedtile().md) — Creates a tiled image by rotating in increments of 30 degrees.
