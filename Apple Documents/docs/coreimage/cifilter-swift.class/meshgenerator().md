---
title: "meshGenerator()"
path: /documentation/coreimage/cifilter-swift.class/meshgenerator()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/meshgenerator()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# meshGenerator()

*Type Method*

Generates a pattern made from an array of line segments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func meshGenerator() -> any CIFilter & CIMeshGenerator
```

## Return Value

The generated image.

## Discussion

This method generates a mesh generator image. The effect uses an array of line segments to create the resulting image.

The mesh generator filter uses the following properties:

- **`inputMesh`**: An `array` of line segments stored as an array of [`CIVector`](../civector.md), each containing a start point and end point.
- **`color`**: A [`CIColor`](../cicolor.md) representing the color used to make the mesh.
- **`width`**: A `float` representing the width of the line segments as an [`NSNumber`](../../foundation/nsnumber.md)

The following code creates a filter that generates a green star made from mesh segments:

```swift
func mesh(mesh: NSdata) -> CIImage {
    let meshGenerator = CIFilter.meshGenerator()
    meshGenerator.color = CIColor.green
    meshGenerator.width = 3
    meshGenerator.inputmesh = mesh
    return meshGenerator.outputImage!
}
```

![A set of green mesh line segments connected together to draw a five-point star pattern.](https://developer.apple.com/images/com.apple.coreimage/media-3590974@2x.png)

## See Also

### Filters

- [`attributedTextImageGenerator()`](attributedtextimagegenerator().md) — Generates an attributed-text image.
- [`aztecCodeGenerator()`](azteccodegenerator().md) — Generates a low-density barcode.
- [`barcodeGenerator()`](barcodegenerator().md) — Generates a barcode as an image from the descriptor.
- [`blurredRectangleGenerator()`](blurredrectanglegenerator().md) — Generates a blurred rectangle.
- [`checkerboardGenerator()`](checkerboardgenerator().md) — Generates a checkerboard image.
- [`code128BarcodeGenerator()`](code128barcodegenerator().md) — Generates a high-density, linear barcode.
- [`lenticularHaloGenerator()`](lenticularhalogenerator().md) — Generates a lenticular halo image.
- [`pdf417BarcodeGenerator()`](pdf417barcodegenerator().md) — Generates a high-density linear barcode.
- [`qrCodeGenerator()`](qrcodegenerator().md) — Generates a quick response (QR) code image.
- [`randomGenerator()`](randomgenerator().md) — Generates a random filter image.
- [`roundedRectangleGenerator()`](roundedrectanglegenerator().md) — Generates a rounded rectangle image.
- [`roundedRectangleStrokeGenerator()`](roundedrectanglestrokegenerator().md) — Creates an image containing the outline of a rounded rectangle.
- [`starShineGenerator()`](starshinegenerator().md) — Generates a star-shine image.
- [`stripesGenerator()`](stripesgenerator().md) — Generates a line of stripes as an image
- [`sunbeamsGenerator()`](sunbeamsgenerator().md) — Generates an image resembling the sun.
