---
title: "roiTileCount"
path: /documentation/coreimage/ciimageprocessorinput/roitilecount
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/roitilecount
kind: property
module: Core Image
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# roiTileCount

*Instance Property*

This property tells a tiled-input processor how many input tiles will be processed.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var roiTileCount: Int { get }
```

## Discussion

This property is only relevant if your processor implements `/CIImageProcessorKernel/roiTileArrayForInput:arguments:outputRect:`

This can be useful if the processor needs to do work [`CIImageProcessorOutput`](../ciimageprocessoroutput.md) after the last tile is processed.

## See Also

### Instance Properties

- [`digest`](digest.md) — A 64-bit digest that uniquely describes the contents of the input to a processor.
- [`roiTileIndex`](roitileindex.md) — This property tells a tiled-input processor which input tile index is being processed.
