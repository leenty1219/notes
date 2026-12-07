---
title: "attributedTextImageGenerator()"
path: /documentation/coreimage/cifilter-swift.class/attributedtextimagegenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/attributedtextimagegenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# attributedTextImageGenerator()

*Type Method*

Generates an attributed-text image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func attributedTextImageGenerator() -> any CIFilter & CIAttributedTextImageGenerator
```

## Return Value

The generated image.

## Discussion

This method generates an attributed-text image. The effect takes the input string property and the scale factor to scale up the text. You commonly combine this filter with other filters to create a watermark on images.

The attributed-text image generator filter uses the following properties:

- **`text`**: An [`NSAttributedString`](../../foundation/nsattributedstring.md).
- **`scaleFactor`**: A `float` representing the scale of the font to use for the generated text.
- **padding**: A `float` representing the value for an additional number of pixels to pad around the text’s bounding box.

The following code creates a filter that generates an attributed-text image:

```swift
func attributedTextImage() -> CIImage {
    let attributedTextImageFilter = CIFilter.attributedTextImageGenerator()
    attributedTextImageFilter.text = NSAttributedString(string: "Hello world! 👋")
    attributedTextImageFilter.scaleFactor = 10
    attributedTextImageFilter.padding = 5
    return attributedTextImageFilter.outputImage!
}
```

![An image with the text “Hello World!” in black and a hand wave emoticon in yellow skin tone.](https://developer.apple.com/images/com.apple.coreimage/media-3546317@2x.png)

## See Also

### Filters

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
- [`stripesGenerator()`](stripesgenerator().md) — Generates a line of stripes as an image
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
