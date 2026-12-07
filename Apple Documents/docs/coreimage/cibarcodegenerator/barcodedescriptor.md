---
title: "barcodeDescriptor"
path: /documentation/coreimage/cibarcodegenerator/barcodedescriptor
url: https://developer.apple.com/documentation/coreimage/cibarcodegenerator/barcodedescriptor
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# barcodeDescriptor

*Instance Property*

The barcode descriptor to generate an image for.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var barcodeDescriptor: CIBarcodeDescriptor { get set }
```

## See Also

### Related Documentation

- [`CIQRCodeDescriptor`](../ciqrcodedescriptor.md) — A concrete subclass of the Core Image Barcode Descriptor that represents a square QR code symbol.
- [`CIAztecCodeDescriptor`](../ciazteccodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Aztec code symbol.
- [`CIPDF417CodeDescriptor`](../cipdf417codedescriptor.md) — A concrete subclass of Core Image Barcode Descriptor that represents a PDF417 symbol.
- [`CIDataMatrixCodeDescriptor`](../cidatamatrixcodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Data Matrix code symbol.
