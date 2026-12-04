---
title: "CIQRCodeGenerator"
path: /documentation/coreimage/ciqrcodegenerator
url: https://developer.apple.com/documentation/coreimage/ciqrcodegenerator
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIQRCodeGenerator

*Protocol*

The properties you use to configure a QR code generator filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIQRCodeGenerator : CIFilterProtocol
```

## Topics

### Instance Properties

- [`correctionLevel`](ciqrcodegenerator/correctionlevel.md) — The QR code correction level: L, M, Q, or H.
- [`message`](ciqrcodegenerator/message.md) — The message to encode in the QR code.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`qrCodeGenerator()`](cifilter-swift.class/qrcodegenerator().md) — Generates a quick response (QR) code image.

### Protocols

- [`CICode128BarcodeGenerator`](cicode128barcodegenerator.md) — The properties you use to configure a Code 128 barcode generator filter.
- [`CIAttributedTextImageGenerator`](ciattributedtextimagegenerator.md) — The properties you use to configure an attributed-text image generator filter.
- [`CIAztecCodeGenerator`](ciazteccodegenerator.md) — The properties you use to configure an Aztec code generator filter.
- [`CIBarcodeGenerator`](cibarcodegenerator.md) — The properties you use to configure a barcode generator filter.
- [`CIBlurredRectangleGenerator`](ciblurredrectanglegenerator.md)
- [`CIRoundedRectangleStrokeGenerator`](ciroundedrectanglestrokegenerator.md)
- [`CICheckerboardGenerator`](cicheckerboardgenerator.md) — The properties you use to configure a checkerboard generator filter.
- [`CILenticularHaloGenerator`](cilenticularhalogenerator.md) — The properties you use to configure a lenticular halo generator filter.
- [`CIMeshGenerator`](cimeshgenerator.md) — The properties you use to configure a mesh generator filter.
- [`CIPDF417BarcodeGenerator`](cipdf417barcodegenerator.md) — The properties you use to configure a PDF417 barcode generator filter.
- [`CIRandomGenerator`](cirandomgenerator.md) — The properties you use to configure a random generator filter.
- [`CIRoundedRectangleGenerator`](ciroundedrectanglegenerator.md) — The properties you use to configure a rounded rectangle generator filter.
- [`CIRoundedRectangleStrokeGenerator`](ciroundedrectanglestrokegenerator.md)
- [`CIStarShineGenerator`](cistarshinegenerator.md) — The properties you use to configure a star-shine generator filter.
- [`CIStripesGenerator`](cistripesgenerator.md) — The properties you use to configure a stripes generator filter.
