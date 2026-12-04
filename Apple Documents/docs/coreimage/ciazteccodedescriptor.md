---
title: "CIAztecCodeDescriptor"
path: /documentation/coreimage/ciazteccodedescriptor
url: https://developer.apple.com/documentation/coreimage/ciazteccodedescriptor
kind: class
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# CIAztecCodeDescriptor

*Class*

A concrete subclass the Core Image Barcode Descriptor that represents an Aztec code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
class CIAztecCodeDescriptor
```

## Overview

An Aztec code symbol is a 2D barcode format defined by the ISO/IEC 24778:2008 standard. It encodes data in concentric square rings around a central bullseye pattern.

## Topics

### Creating a Descriptor

- [`init(payload:isCompact:layerCount:dataCodewordCount:)`](ciazteccodedescriptor/init(payload_iscompact_layercount_datacodewordcount_)~c377cd.md) — Initializes an Aztec code descriptor for the given payload and parameters.

### Examining a Descriptor

- [`errorCorrectedPayload`](ciazteccodedescriptor/errorcorrectedpayload-swift.property.md) — The error-corrected payload that comprises the the Aztec code symbol.
- [`isCompact`](ciazteccodedescriptor/iscompact-swift.property.md) — A Boolean value telling if the Aztec code is compact.
- [`layerCount`](ciazteccodedescriptor/layercount-swift.property.md) — The number of data layers in the Aztec code symbol.
- [`dataCodewordCount`](ciazteccodedescriptor/datacodewordcount-swift.property.md) — The number of non-error-correction codewords carried by the Aztec code symbol.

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
- [`CIPDF417CodeDescriptor`](cipdf417codedescriptor.md) — A concrete subclass of Core Image Barcode Descriptor that represents a PDF417 symbol.
- [`CIDataMatrixCodeDescriptor`](cidatamatrixcodedescriptor.md) — A concrete subclass the Core Image Barcode Descriptor that represents an Data Matrix code symbol.
