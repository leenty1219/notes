---
title: "checkerboardGenerator()"
path: /documentation/coreimage/cifilter-swift.class/checkerboardgenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/checkerboardgenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# checkerboardGenerator()

*Type Method*

Generates a checkerboard image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func checkerboardGenerator() -> any CIFilter & CICheckerboardGenerator
```

## Return Value

The generated image.

## Discussion

This method generates a checkerboard pattern as an image. The effect requires the size, sharpness, and color properties to create the pattern.

The checkerboard generator filter uses the following properties:

- **`center`**: A `vector` representing the center of the image as a [`CIVector`](../civector.md).
- **`color0`**: A [`CIColor`](../cicolor.md) representing the first color of the pattern.
- **`color1`**: A [`CIColor`](../cicolor.md) representing the second color of the pattern.
- **`sharpness`**: A `float` representing the sharpness of the pattern as an [`NSNumber`](../../foundation/nsnumber.md).
- **`width`**: A `float` representing the width of the checkerboard squares as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that generates a black-and-white checkered pattern:

```swift
func checkerBoard() -> CIImage {
    let checkerBoardGenerator = CIFilter.checkerboardGenerator()
    checkerBoardGenerator.setDefaults()
    checkerBoardGenerator.center = CGPoint(x: 0, y: 0)
    checkerBoardGenerator.color0 = .white
    checkerBoardGenerator.color1 = .black
    checkerBoardGenerator.width = 40
    checkerBoardGenerator.sharpness = 1
    return checkerBoardGenerator.outputImage!
}
```

![An image of small black-and-white squares repeating, creating a checkerboard pattern.](https://developer.apple.com/images/com.apple.coreimage/media-3590970@2x.png)

## See Also

### Filters

- [`attributedTextImageGenerator()`](attributedtextimagegenerator().md) — Generates an attributed-text image.
- [`aztecCodeGenerator()`](azteccodegenerator().md) — Generates a low-density barcode.
- [`barcodeGenerator()`](barcodegenerator().md) — Generates a barcode as an image from the descriptor.
- [`blurredRectangleGenerator()`](blurredrectanglegenerator().md) — Generates a blurred rectangle.
- [`code128BarcodeGenerator()`](code128barcodegenerator().md) — Generates a high-density, linear barcode.
- [`lenticularHaloGenerator()`](lenticularhalogenerator().md) — Generates a lenticular halo image.
- [`meshGenerator()`](meshgenerator().md) — Generates a pattern made from an array of line segments.
- [`pdf417BarcodeGenerator()`](pdf417barcodegenerator().md) — Generates a high-density linear barcode.
- [`qrCodeGenerator()`](qrcodegenerator().md) — Generates a quick response (QR) code image.
- [`randomGenerator()`](randomgenerator().md) — Generates a random filter image.
- [`roundedRectangleGenerator()`](roundedrectanglegenerator().md) — Generates a rounded rectangle image.
- [`roundedRectangleStrokeGenerator()`](roundedrectanglestrokegenerator().md) — Creates an image containing the outline of a rounded rectangle.
- [`starShineGenerator()`](starshinegenerator().md) — Generates a star-shine image.
- [`stripesGenerator()`](stripesgenerator().md) — Generates a line of stripes as an image
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
