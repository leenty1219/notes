---
title: "MLMetricKey"
path: /documentation/coreml/mlmetrickey
url: https://developer.apple.com/documentation/coreml/mlmetrickey
kind: class
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLMetricKey

*Class*

A key for the metrics dictionary in an update context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MLMetricKey
```

## Topics

### Getting the keys

- [`lossValue`](mlmetrickey/lossvalue.md) — The key you use to access the current loss (a `float` value).
- [`epochIndex`](mlmetrickey/epochindex.md) — The key you use to access the epoch index (an `Int64` value).
- [`miniBatchIndex`](mlmetrickey/minibatchindex.md) — The key you use to access the mini-batch index (an `Int64` value) within an epoch.

### Supporting types

- [`MLKey`](mlkey.md) — An abstract base class for machine learning key types.

## Relationships

### Inherits From

- [`MLKey`](mlkey.md) — An abstract base class for machine learning key types.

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

### Evaluating the update

- [`metrics`](mlupdatecontext/metrics.md) — The training metrics of the model for the update task, contained in a dictionary.
