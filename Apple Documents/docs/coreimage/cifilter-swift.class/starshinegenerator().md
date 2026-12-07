---
title: "starShineGenerator()"
path: /documentation/coreimage/cifilter-swift.class/starshinegenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/starshinegenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# starShineGenerator()

*Type Method*

Generates a star-shine image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func starShineGenerator() -> any CIFilter & CIStarShineGenerator
```

## Return Value

The generated image.

## Discussion

This method generates a star-shine image. The effect is similar to a supernova effect. You can use this filter to simulate a lens flare.

The star-shine generator filter uses the following properties:

- **`center`**: A `vector` representing the center of the flare as a [`CGPoint`](../../corefoundation/cgpoint.md).
- **`color`**: A color representing the color of the flare as a [`cgColor`](../../uikit/uicolor/cgcolor.md).
- **`radius`**: A `float` representing the radius of the flare as an [`NSNumber`](../../foundation/nsnumber.md).
- **`crossScale`**: A `float` representing the cross flare size relative to the round central flare as an [`NSNumber`](../../foundation/nsnumber.md).
- **`crossAngle`**: A `float` representing the angle of the flare as an [`NSNumber`](../../foundation/nsnumber.md).
- **`crossOpacity`**: A `float` representing the thickness of the cross opacity as an [`NSNumber`](../../foundation/nsnumber.md).
- **`crossWidth`**: A `float` representing the cross width as an [`NSNumber`](../../foundation/nsnumber.md).
- **`epsilon`**: A `float` representing the epsilon as an [`NSNumber`](../../foundation/nsnumber.md).

The following code generates a star-shaped silhouette with a black background.

```swift
func starShine() -> CIImage {
    let starShineGenerator = CIFilter.starShineGenerator()
    starShineGenerator.center = CGPoint(x: 150, y: 150)
    starShineGenerator.color = .green
    starShineGenerator.radius = 50
    starShineGenerator.crossScale = 15
    starShineGenerator.crossAngle = 0.60
    starShineGenerator.crossOpacity = -2
    starShineGenerator.crossWidth = 2.5
    starShineGenerator.epsilon = -2.0
    return starShineGenerator.outputImage!
}
```

![A picture of an object that is similar to a square with the corners stretched farther out from the body and a green gradient behind the star shine.](https://developer.apple.com/images/com.apple.coreimage/media-3590972@2x.png)

## See Also

### Filters

- [`attributedTextImageGenerator()`](attributedtextimagegenerator().md) — Generates an attributed-text image.
- [`aztecCodeGenerator()`](azteccodegenerator().md) — Generates a low-density barcode.
- [`barcodeGenerator()`](barcodegenerator().md) — Generates a barcode as an image from the descriptor.
- [`blurredRectangleGenerator()`](blurredrectanglegenerator().md) — Generates a blurred rectangle.
- [`checkerboardGenerator()`](checkerboardgenerator().md) — Generates a checkerboard image.
- [`code128BarcodeGenerator()`](code128barcodegenerator().md) — Generates a high-density, linear barcode.
- [`lenticularHaloGenerator()`](lenticularhalogenerator().md) — Generates a lenticular halo image.
- [`meshGenerator()`](meshgenerator().md) — Generates a pattern made from an array of line segments.
- [`pdf417BarcodeGenerator()`](pdf417barcodegenerator().md) — Generates a high-density linear barcode.
- [`qrCodeGenerator()`](qrcodegenerator().md) — Generates a quick response (QR) code image.
- [`randomGenerator()`](randomgenerator().md) — Generates a random filter image.
- [`roundedRectangleGenerator()`](roundedrectanglegenerator().md) — Generates a rounded rectangle image.
- [`roundedRectangleStrokeGenerator()`](roundedrectanglestrokegenerator().md) — Creates an image containing the outline of a rounded rectangle.
- [`stripesGenerator()`](stripesgenerator().md) — Generates a line of stripes as an image
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
