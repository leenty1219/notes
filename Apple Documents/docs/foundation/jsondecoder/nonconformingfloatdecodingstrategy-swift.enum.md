---
title: "JSONDecoder.NonConformingFloatDecodingStrategy"
path: /documentation/foundation/jsondecoder/nonconformingfloatdecodingstrategy-swift.enum
url: https://developer.apple.com/documentation/foundation/jsondecoder/nonconformingfloatdecodingstrategy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder.NonConformingFloatDecodingStrategy

*Enumeration*

The strategies for encoding nonconforming floating-point numbers, also known as IEEE 754 exceptional values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NonConformingFloatDecodingStrategy
```

## Overview

The IEEE 754 floating-point specification defines exceptional values, which include [`infinity`](../../swift/floatingpoint/infinity.md) and [`nan`](../../swift/floatingpoint/nan.md).

## Topics

### Exceptional Values

- [`JSONDecoder.NonConformingFloatDecodingStrategy.convertFromString(positiveInfinity:negativeInfinity:nan:)`](nonconformingfloatdecodingstrategy-swift.enum/convertfromstring(positiveinfinity_negativeinfinity_nan_)~1d37d1.md) — The strategy that decodes exceptional floating-point values from a specified string representation.
- [`JSONDecoder.NonConformingFloatDecodingStrategy.throw`](nonconformingfloatdecodingstrategy-swift.enum/throw.md) — The strategy that throws an error upon decoding an exceptional floating-point value.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Decoding Exceptional Numbers

- [`nonConformingFloatDecodingStrategy`](nonconformingfloatdecodingstrategy-swift.property.md) — The strategy used by a decoder when it encounters exceptional floating-point values.
