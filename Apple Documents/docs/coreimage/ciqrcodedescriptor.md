---
title: "CIQRCodeDescriptor"
path: /documentation/coreimage/ciqrcodedescriptor
url: https://developer.apple.com/documentation/coreimage/ciqrcodedescriptor
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIQRCodeDescriptor

*Class*

A concrete subclass of the Core Image Barcode Descriptor that represents a square QR code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIQRCodeDescriptor
```

## Overview

ISO/IEC 18004 defines versions from 1 to 40, where a higher symbol version indicates a larger data-carrying capacity. QR Codes can encode text, vCard contact information, or Uniform Resource Identifiers (URI).

## Topics

### Creating a Descriptor

- [`init(payload:symbolVersion:maskPattern:errorCorrectionLevel:)`](ciqrcodedescriptor/init(payload_symbolversion_maskpattern_errorcorrectionlevel_)~81e4fe.md) — Initializes a QR code descriptor for the given payload and parameters.

### Examining a Descriptor

- [`errorCorrectedPayload`](ciqrcodedescriptor/errorcorrectedpayload-swift.property.md) — The error-corrected codeword payload that comprises the QR code symbol.
- [`symbolVersion`](ciqrcodedescriptor/symbolversion-swift.property.md) — The version of the QR code which corresponds to the size of the QR code symbol.
- [`maskPattern`](ciqrcodedescriptor/maskpattern-swift.property.md) — The data mask pattern for the QR code symbol.
- [`errorCorrectionLevel`](ciqrcodedescriptor/errorcorrectionlevel-swift.property.md) — The error correction level of the QR code symbol.

### Error Correction Constants

- [`CIQRCodeDescriptor.ErrorCorrectionLevel`](ciqrcodedescriptor/errorcorrectionlevel-swift.enum.md) — Constants indicating the percentage of the symbol that is dedicated to error correction.

## Relationships

### Inherits From

- [`CIBarcodeDescriptor`](cibarcodedescriptor.md) — An abstract base class that represents a machine-readable code’s attributes.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Barcode Descriptions

- [`CIBarcodeDescriptor`](cibarcodedescriptor.md) — An abstract base class that represents a machine-readable code’s attributes.
- [`CIAztecCodeDescriptor`](ciazteccodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Aztec code symbol.
- [`CIPDF417CodeDescriptor`](cipdf417codedescriptor.md) — A concrete subclass of Core Image Barcode Descriptor that represents a PDF417 symbol.
- [`CIDataMatrixCodeDescriptor`](cidatamatrixcodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Data Matrix code symbol.
