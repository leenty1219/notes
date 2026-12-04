---
title: "buildExpression(_:)"
path: /documentation/coretransferable/transferrepresentationbuilder/buildexpression(_:)-3z8sl
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationbuilder/buildexpression(_:)-3z8sl
kind: method
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildExpression(_:)

*Type Method*

Builds a transfer representation from an expression.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildExpression<R>(_ content: R) -> R where Item == R.Item, R : TransferRepresentation
```

## See Also

### Building a transfer representation

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md) — Passes a single transfer representation to the builder unmodified.
- [`buildExpression(_:)`](buildexpression(__)-6qtdp~839b89.md) — Builds an encodable and decodable transfer representation from an expression.
