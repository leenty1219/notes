---
title: "CIPDF417CodeDescriptor"
path: /documentation/coreimage/cipdf417codedescriptor
url: https://developer.apple.com/documentation/coreimage/cipdf417codedescriptor
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIPDF417CodeDescriptor

*Class*

A concrete subclass of Core Image Barcode Descriptor that represents a PDF417 symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIPDF417CodeDescriptor
```

## Overview

PDF417 is a stacked linear barcode symbol format used predominantly in transport, ID cards, and inventory management. Each pattern in the code comprises 4 bars and spaces, 17 units long.

Refer to the ISO/IEC 15438:2006(E) for the PDF417 symbol specification.

## Topics

### Creating a Descriptor

- [`init(payload:isCompact:rowCount:columnCount:)`](cipdf417codedescriptor/init(payload_iscompact_rowcount_columncount_)~fb3fb5.md) — Initializes an PDF417 code descriptor for the given payload and parameters.

### Examining a Descriptor

- [`errorCorrectedPayload`](cipdf417codedescriptor/errorcorrectedpayload-swift.property.md) — The error-corrected payload containing the data encoded in the PDF417 code symbol.
- [`isCompact`](cipdf417codedescriptor/iscompact-swift.property.md) — A boolean value telling if the PDF417 code is compact.
- [`rowCount`](cipdf417codedescriptor/rowcount-swift.property.md) — The number of rows in the PDF417 code symbol.
- [`columnCount`](cipdf417codedescriptor/columncount-swift.property.md) — The number of columns in the PDF417 code symbol.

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
- [`CIQRCodeDescriptor`](ciqrcodedescriptor.md) — A concrete subclass of the Core Image Barcode Descriptor that represents a square QR code symbol.
- [`CIAztecCodeDescriptor`](ciazteccodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Aztec code symbol.
- [`CIDataMatrixCodeDescriptor`](cidatamatrixcodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Data Matrix code symbol.
