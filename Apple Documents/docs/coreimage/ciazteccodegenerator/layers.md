---
title: "layers"
path: /documentation/coreimage/ciazteccodegenerator/layers
url: https://developer.apple.com/documentation/coreimage/ciazteccodegenerator/layers
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# layers

*Instance Property*

The number of Aztec layers, a value from 1 to 32.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var layers: Float { get set }
```

## Discussion

Set to `nil` for automatic.

## See Also

### Instance Properties

- [`compactStyle`](compactstyle.md) — A Boolean that specifies whether to force a compact style Aztec code.
- [`correctionLevel`](correctionlevel.md) — The Aztec error correction, a value from 5 to 95.
- [`message`](message.md) — The message to encode in the Aztec barcode.
