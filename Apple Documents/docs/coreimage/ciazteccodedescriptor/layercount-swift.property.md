---
title: "layerCount"
path: /documentation/coreimage/ciazteccodedescriptor/layercount-swift.property
url: https://developer.apple.com/documentation/coreimage/ciazteccodedescriptor/layercount-swift.property
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# layerCount

*Instance Property*

The number of data layers in the Aztec code symbol.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var layerCount: Int { get }
```

## Discussion

Combined with [`isCompact`](iscompact-swift.property.md), the number of data layers determines the number of
modules in the Aztec Code symbol. Valid values range from 1 to 32. Compact symbols can have up to 4 data layers.

The number of data layers also determines the number of bits in each data codeword of the message carried by the Aztec Code symbol.

## See Also

### Examining a Descriptor

- [`errorCorrectedPayload`](errorcorrectedpayload-swift.property.md) — The error-corrected payload that comprises the the Aztec code symbol.
- [`isCompact`](iscompact-swift.property.md) — A Boolean value telling if the Aztec code is compact.
- [`dataCodewordCount`](datacodewordcount-swift.property.md) — The number of non-error-correction codewords carried by the Aztec code symbol.
