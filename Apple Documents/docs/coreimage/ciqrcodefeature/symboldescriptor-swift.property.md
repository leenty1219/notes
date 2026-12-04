---
title: "symbolDescriptor"
path: /documentation/coreimage/ciqrcodefeature/symboldescriptor-swift.property
url: https://developer.apple.com/documentation/coreimage/ciqrcodefeature/symboldescriptor-swift.property
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# symbolDescriptor

*Instance Property*

An abstract representation of a QR Code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var symbolDescriptor: CIQRCodeDescriptor? { get }
```

## Discussion

The property is a [`CIQRCodeDescriptor`](../ciqrcodedescriptor.md) instance that contains the payload, symbol version, mask pattern, and error correction level, so the QR Code can be reproduced.

## See Also

### Decoding a Detected Barcode

- [`messageString`](messagestring.md) — The string decoded from the detected barcode.
