---
title: "init(payload:isCompact:layerCount:dataCodewordCount:)"
path: /documentation/coreimage/ciazteccodedescriptor/init(payload:iscompact:layercount:datacodewordcount:)
url: https://developer.apple.com/documentation/coreimage/ciazteccodedescriptor/init(payload:iscompact:layercount:datacodewordcount:)
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(payload:isCompact:layerCount:dataCodewordCount:)

*Initializer*

Initializes an Aztec code descriptor for the given payload and parameters.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init?(payload errorCorrectedPayload: Data, isCompact: Bool, layerCount: Int, dataCodewordCount: Int)
```

## Parameters

- `errorCorrectedPayload`: The data to encode in the Aztec code symbol.
- `isCompact`: A Boolean indicating whether or not the Aztec code is compact.
- `layerCount`: The number of layers in the Aztec code, from 1 to 32.
- `dataCodewordCount`: The number of codewords in the Aztec code, from 1 to 2048.

## Return Value

 An initialized [`CIAztecCodeDescriptor`](../ciazteccodedescriptor.md) instance or `nil` if the parameters are invalid
