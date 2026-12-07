---
title: "buildExpression(_:)"
path: /documentation/coretransferable/transferrepresentationbuilder/buildexpression(_:)-6qtdp
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationbuilder/buildexpression(_:)-6qtdp
kind: method
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildExpression(_:)

*Type Method*

Builds an encodable and decodable transfer representation from an expression.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildExpression<Encoder, Decoder>(_ content: CodableRepresentation<Item, Encoder, Decoder>) -> CodableRepresentation<Item, Encoder, Decoder> where Item : Decodable, Item : Encodable, Encoder : TopLevelEncoder, Decoder : TopLevelDecoder, Encoder.Output == Data, Decoder.Input == Data
```

## See Also

### Building a transfer representation

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md) — Passes a single transfer representation to the builder unmodified.
- [`buildExpression(_:)`](buildexpression(__)-3z8sl~deb864.md) — Builds a transfer representation from an expression.
