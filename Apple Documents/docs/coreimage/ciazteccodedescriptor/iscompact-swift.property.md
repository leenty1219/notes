---
title: "isCompact"
path: /documentation/coreimage/ciazteccodedescriptor/iscompact-swift.property
url: https://developer.apple.com/documentation/coreimage/ciazteccodedescriptor/iscompact-swift.property
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# isCompact

*Instance Property*

A Boolean value telling if the Aztec code is compact.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var isCompact: Bool { get }
```

## Discussion

Compact Aztec symbols use one-fewer ring in the central finder pattern than full-range Aztec symbols of the same number of data layers.

## See Also

### Examining a Descriptor

- [`errorCorrectedPayload`](errorcorrectedpayload-swift.property.md) — The error-corrected payload that comprises the the Aztec code symbol.
- [`layerCount`](layercount-swift.property.md) — The number of data layers in the Aztec code symbol.
- [`dataCodewordCount`](datacodewordcount-swift.property.md) — The number of non-error-correction codewords carried by the Aztec code symbol.
