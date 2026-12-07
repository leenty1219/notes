---
title: "MLImageSizeConstraintType"
path: /documentation/coreml/mlimagesizeconstrainttype
url: https://developer.apple.com/documentation/coreml/mlimagesizeconstrainttype
kind: enum
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLImageSizeConstraintType

*Enumeration*

The modes that determine how the model defines a feature’s image size constraint.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum MLImageSizeConstraintType
```

## Topics

### Constraint types

- [`MLImageSizeConstraintType.range`](mlimagesizeconstrainttype/range.md) — The image feature accepts image sizes defined by a range of widths and a range of heights.
- [`MLImageSizeConstraintType.enumerated`](mlimagesizeconstrainttype/enumerated.md) — The image feature accepts image sizes listed in an array.
- [`MLImageSizeConstraintType.unspecified`](mlimagesizeconstrainttype/unspecified.md) — The image size constraint is not configured and should be ignored.

### Creating a constraint type

- [`init(rawValue:)`](mlimagesizeconstrainttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining relevant constraints

- [`type`](mlimagesizeconstraint/type.md) — Indicator of which properties to inspect for this image size constraint.
