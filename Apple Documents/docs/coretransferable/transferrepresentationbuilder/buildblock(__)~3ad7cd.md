---
title: "buildBlock(_:)"
path: /documentation/coretransferable/transferrepresentationbuilder/buildblock(_:)
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationbuilder/buildblock(_:)
kind: method
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildBlock(_:)

*Type Method*

Passes a single transfer representation to the builder unmodified.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildBlock<Content>(_ content: Content) -> Content where Item == Content.Item, Content : TransferRepresentation
```

## See Also

### Building a transfer representation

- [`buildExpression(_:)`](buildexpression(__)-3z8sl~deb864.md) — Builds a transfer representation from an expression.
- [`buildExpression(_:)`](buildexpression(__)-6qtdp~839b89.md) — Builds an encodable and decodable transfer representation from an expression.
