---
title: "compactStyle"
path: /documentation/coreimage/ciazteccodegenerator/compactstyle
url: https://developer.apple.com/documentation/coreimage/ciazteccodegenerator/compactstyle
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# compactStyle

*Instance Property*

A Boolean that specifies whether to force a compact style Aztec code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var compactStyle: Float { get set }
```

## Discussion

Set to `nil` for automatic.

## See Also

### Instance Properties

- [`correctionLevel`](correctionlevel.md) — The Aztec error correction, a value from 5 to 95.
- [`layers`](layers.md) — The number of Aztec layers, a value from 1 to 32.
- [`message`](message.md) — The message to encode in the Aztec barcode.
