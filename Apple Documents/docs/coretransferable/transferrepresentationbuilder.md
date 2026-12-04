---
title: "TransferRepresentationBuilder"
path: /documentation/coretransferable/transferrepresentationbuilder
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationbuilder
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# TransferRepresentationBuilder

*Structure*

Creates a transfer representation by composing existing transfer representations.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@resultBuilder struct TransferRepresentationBuilder<Item> where Item : Transferable
```

## Topics

### Building a transfer representation

- [`buildBlock(_:)`](transferrepresentationbuilder/buildblock(__)~3ad7cd.md) — Passes a single transfer representation to the builder unmodified.
- [`buildExpression(_:)`](transferrepresentationbuilder/buildexpression(__)-3z8sl~deb864.md) — Builds a transfer representation from an expression.
- [`buildExpression(_:)`](transferrepresentationbuilder/buildexpression(__)-6qtdp~839b89.md) — Builds an encodable and decodable transfer representation from an expression.

### Combining transfer representations

- [`buildBlock(_:_:)`](transferrepresentationbuilder/buildblock(____)~266e03.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:)`](transferrepresentationbuilder/buildblock(______)~4e28c0.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:)`](transferrepresentationbuilder/buildblock(________)~a00974.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(__________)~e7c746.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(____________)~499789.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(______________)~c8ee34.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(________________)~0f5316.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(__________________)~6038ef.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](transferrepresentationbuilder/buildblock(____________________)~d8113f.md) — Combines multiple transfer representations into a single transfer representation.

## See Also

### Supporting types

- [`TupleTransferRepresentation`](tupletransferrepresentation.md) — A wrapper type for tuples that contain transfer representations.
