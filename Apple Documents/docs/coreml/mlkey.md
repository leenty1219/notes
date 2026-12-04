---
title: "MLKey"
path: /documentation/coreml/mlkey
url: https://developer.apple.com/documentation/coreml/mlkey
kind: class
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLKey

*Class*

An abstract base class for machine learning key types.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MLKey
```

## Overview

You don’t create use this class directly. Instead, use a class that inherits from this one, such as [`MLParameterKey`](mlparameterkey.md) or [`MLMetricKey`](mlmetrickey.md).

## Topics

### Retrieving a key’s information

- [`name`](mlkey/name.md) — The name of the machine learning key.
- [`scope`](mlkey/scope.md) — The applicable scope of the machine learning key.

### Initializers

- [`init(coder:)`](mlkey/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`MLMetricKey`](mlmetrickey.md) — A key for the metrics dictionary in an update context.
- [`MLParameterKey`](mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Supporting types

- [`MLModelConfiguration`](mlmodelconfiguration.md) — The settings for creating or updating a machine learning model.
- [`MLOptimizationHints`](mloptimizationhints-swift.struct.md)
