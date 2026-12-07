---
title: "DropOperation.Set"
path: /documentation/swiftui/dropoperation/set
url: https://developer.apple.com/documentation/swiftui/dropoperation/set
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropOperation.Set

*Structure*

A set of drop operations, corresponding to matching cases in `DropOperation`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct Set
```

## Topics

### Initializers

- [`init(rawValue:)`](set/init(rawvalue_)~856649.md) — Creates a set of drop operations using the provided raw value.

### Type Properties

- [`alias`](set/alias.md)
- [`cancel`](set/cancel.md) — Cancel the operation.
- [`copy`](set/copy.md) — Copy the data to the modified view.
- [`delete`](set/delete.md) — Delete the data.
- [`forbidden`](set/forbidden.md) — The operation is forbidden.
- [`move`](set/move.md) — Move the data represented by the drag items instead of copying it.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
