---
title: "digest"
path: /documentation/coreimage/ciimageprocessorinput/digest
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorinput/digest
kind: property
module: Core Image
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# digest

*Instance Property*

A 64-bit digest that uniquely describes the contents of the input to a processor.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var digest: UInt64 { get }
```

## Discussion

This digest will change if the graph of the input changes in any way.

## See Also

### Instance Properties

- [`roiTileCount`](roitilecount.md) — This property tells a tiled-input processor how many input tiles will be processed.
- [`roiTileIndex`](roitileindex.md) — This property tells a tiled-input processor which input tile index is being processed.
