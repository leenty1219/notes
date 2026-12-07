---
title: "stripesGenerator()"
path: /documentation/coreimage/cifilter-swift.class/stripesgenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/stripesgenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# stripesGenerator()

*Type Method*

Generates a line of stripes as an image

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func stripesGenerator() -> any CIFilter & CIStripesGenerator
```

## Return Value

The generated image.

## Discussion

This method generates a vertical stripped line pattern as an image.

The stripes generator filter uses the following properties:

- **`center`**: A [`CIVector`](../civector.md) representing the center of the image.
- **`color0`**: A [`CIColor`](../cicolor.md) representing the stripes color.
- **`color1`**: A [`CIColor`](../cicolor.md) representing the background color.
- **`width`**: A `float` representing the width of the lines as an [`NSNumber`](../../foundation/nsnumber.md).
- **`sharpness`**: A `float` representing the sharpness of the lines as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that generates a black and white vertical striped image:

```swift
func stripes() -> CIImage {
    let stripesGenerator = CIFilter.stripesGenerator()
    stripesGenerator.center = CGPoint(x: 150, y: 150)
    stripesGenerator.color0 = .white
    stripesGenerator.color1 = .black
    stripesGenerator.width = 80
    stripesGenerator.sharpness = 1
    return stripesGenerator.outputImage!
}
```

![A series of vertical black and white lines repeating the entire image.](https://developer.apple.com/images/com.apple.coreimage/media-3590971@2x.png)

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
- [`starShineGenerator()`](starshinegenerator().md) — Generates a star-shine image.
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
