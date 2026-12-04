---
title: "MLFeatureType"
path: /documentation/coreml/mlfeaturetype
url: https://developer.apple.com/documentation/coreml/mlfeaturetype
kind: enum
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLFeatureType

*Enumeration*

The possible types for feature values, input features, and output features.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum MLFeatureType
```

## Topics

### Feature types

- [`MLFeatureType.int64`](mlfeaturetype/int64.md) — The type for integer features and feature values.
- [`MLFeatureType.double`](mlfeaturetype/double.md) — The type for double features and feature values.
- [`MLFeatureType.image`](mlfeaturetype/image.md) — The type for image features and feature values.
- [`MLFeatureType.multiArray`](mlfeaturetype/multiarray.md) — The type for multidimensional array features and feature values.
- [`MLFeatureType.string`](mlfeaturetype/string.md) — The type for string features and feature values.
- [`MLFeatureType.dictionary`](mlfeaturetype/dictionary.md) — The type for dictionary features and feature values.
- [`MLFeatureType.sequence`](mlfeaturetype/sequence.md) — The type for sequence features and feature values.
- [`MLFeatureType.state`](mlfeaturetype/state.md) — MLState. Represents a model state that may be updated in each inference.
- [`MLFeatureType.invalid`](mlfeaturetype/invalid.md) — The type for invalid feature values.

### Creating a feature type

- [`init(rawValue:)`](mlfeaturetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting types

- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MLMultiArray`](mlmultiarray.md) — A machine learning collection type that stores numeric values in an array with multiple dimensions.
- [`MLSequence`](mlsequence.md) — A machine learning collection type that stores a series of strings or integers.
