---
title: "PropertyListSerialization.MutabilityOptions"
path: /documentation/foundation/propertylistserialization/mutabilityoptions
url: https://developer.apple.com/documentation/foundation/propertylistserialization/mutabilityoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# PropertyListSerialization.MutabilityOptions

*Structure*

These constants specify mutability options in property lists.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct MutabilityOptions
```

## Topics

### Constants

- [`mutableContainers`](mutabilityoptions/mutablecontainers.md) — Causes the returned property list to have mutable containers but immutable leaves.
- [`mutableContainersAndLeaves`](mutabilityoptions/mutablecontainersandleaves.md) — Causes the returned property list to have mutable containers and leaves.

### Initializers

- [`init(rawValue:)`](mutabilityoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`PropertyListSerialization.PropertyListFormat`](propertylistformat.md) — These constants are used to specify a property list serialization format.
- [`PropertyListSerialization.ReadOptions`](readoptions.md) — The only read options supported are described in [`PropertyListSerialization.MutabilityOptions`](mutabilityoptions.md).
