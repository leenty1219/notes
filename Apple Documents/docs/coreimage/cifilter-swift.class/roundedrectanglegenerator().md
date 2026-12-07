---
title: "roundedRectangleGenerator()"
path: /documentation/coreimage/cifilter-swift.class/roundedrectanglegenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/roundedrectanglegenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# roundedRectangleGenerator()

*Type Method*

Generates a rounded rectangle image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func roundedRectangleGenerator() -> any CIFilter & CIRoundedRectangleGenerator
```

## Return Value

The generated image.

## Discussion

This method generates a rounded rectangle image with the specified size, corner radius, and color properties.

The rounded rectangle generator filter uses the following properties:

- **`color`**: A [`CIColor`](../cicolor.md) representing the color of the rounded rectangle.
- **`extent`**: A [`CGRect`](../../corefoundation/cgrect.md) representing the size of the rounded rectangle.
- **`radius`**: A `float` representing the curve of the rectangle’s corners.

The following code creates a filter that generates a light blue square with rounded corners:

```swift
func roundedRectangle () -> CIImage {
    let roundedRectangleGenerator = CIFilter.roundedRectangleGenerator()
    roundedRectangleGenerator.color = CIColor(red: 96/255, green: 173/255, blue: 193/255)
    roundedRectangleGenerator.extent = CGRect(x: 0, y: 1, width: 700, height: 700)
    roundedRectangleGenerator.radius = 100
    return roundedRectangleGenerator.outputImage!
}
```

![A light blue square with rounded corners.](https://developer.apple.com/images/com.apple.coreimage/media-3546319@2x.png)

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
- [`roundedRectangleStrokeGenerator()`](roundedrectanglestrokegenerator().md) — Creates an image containing the outline of a rounded rectangle.
- [`starShineGenerator()`](starshinegenerator().md) — Generates a star-shine image.
- [`stripesGenerator()`](stripesgenerator().md) — Generates a line of stripes as an image
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
