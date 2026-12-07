---
title: "descriptorWithPayload:isCompact:layerCount:dataCodewordCount:"
path: /documentation/coreimage/ciazteccodedescriptor/descriptorwithpayload:iscompact:layercount:datacodewordcount:
url: https://developer.apple.com/documentation/coreimage/ciazteccodedescriptor/descriptorwithpayload:iscompact:layercount:datacodewordcount:
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# descriptorWithPayload:isCompact:layerCount:dataCodewordCount:

*Type Method*

Creates an Aztec code descriptor for the given payload and parameters.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```occ
+ (instancetype) descriptorWithPayload:(NSData *) errorCorrectedPayload isCompact:(BOOL) isCompact layerCount:(NSInteger) layerCount dataCodewordCount:(NSInteger) dataCodewordCount;
```

## Parameters

- `errorCorrectedPayload`: The data to encode in the Aztec code symbol.
- `isCompact`: A Boolean indicating whether or not the Aztec code is compact.
- `layerCount`: The number of layers in the Aztec code, from 1 to 32.
- `dataCodewordCount`: The number of codewords in the Aztec code, from 1 to 2048.

## Return Value

 An autoreleased [`CIAztecCodeDescriptor`](../ciazteccodedescriptor.md) instance or `nil` if the parameters are invalid

## See Also

### Creating a Descriptor

- [`init(payload:isCompact:layerCount:dataCodewordCount:)`](init(payload_iscompact_layercount_datacodewordcount_)~c377cd.md) — Initializes an Aztec code descriptor for the given payload and parameters.
