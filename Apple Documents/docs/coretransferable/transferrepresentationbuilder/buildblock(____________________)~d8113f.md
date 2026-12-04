---
title: "buildBlock(_:_:_:_:_:_:_:_:_:_:)"
path: /documentation/coretransferable/transferrepresentationbuilder/buildblock(_:_:_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/coretransferable/transferrepresentationbuilder/buildblock(_:_:_:_:_:_:_:_:_:_:)
kind: method
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildBlock(_:_:_:_:_:_:_:_:_:_:)

*Type Method*

Combines multiple transfer representations into a single transfer representation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildBlock<C1, C2, C3, C4, C5, C6, C7, C8, C9, C10>(_ content1: C1, _ content2: C2, _ content3: C3, _ content4: C4, _ content5: C5, _ content6: C6, _ content7: C7, _ content8: C8, _ content9: C9, _ content10: C10) -> TupleTransferRepresentation<Item, (C1, C2, C3, C4, C5, C6, C7, C8, C9, C10)> where Item == C1.Item, C1 : TransferRepresentation, C2 : TransferRepresentation, C3 : TransferRepresentation, C4 : TransferRepresentation, C5 : TransferRepresentation, C6 : TransferRepresentation, C7 : TransferRepresentation, C8 : TransferRepresentation, C9 : TransferRepresentation, C10 : TransferRepresentation, C1.Item == C2.Item, C2.Item == C3.Item, C3.Item == C4.Item, C4.Item == C5.Item, C5.Item == C6.Item, C6.Item == C7.Item, C7.Item == C8.Item, C8.Item == C9.Item, C9.Item == C10.Item
```

## See Also

### Combining transfer representations

- [`buildBlock(_:_:)`](buildblock(____)~266e03.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:)`](buildblock(______)~4e28c0.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:)`](buildblock(________)~a00974.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:)`](buildblock(__________)~e7c746.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:)`](buildblock(____________)~499789.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:)`](buildblock(______________)~c8ee34.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:_:)`](buildblock(________________)~0f5316.md) — Combines multiple transfer representations into a single transfer representation.
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](buildblock(__________________)~6038ef.md) — Combines multiple transfer representations into a single transfer representation.
