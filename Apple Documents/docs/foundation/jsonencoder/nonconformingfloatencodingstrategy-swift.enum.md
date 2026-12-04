---
title: "JSONEncoder.NonConformingFloatEncodingStrategy"
path: /documentation/foundation/jsonencoder/nonconformingfloatencodingstrategy-swift.enum
url: https://developer.apple.com/documentation/foundation/jsonencoder/nonconformingfloatencodingstrategy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONEncoder.NonConformingFloatEncodingStrategy

*Enumeration*

The strategies for encoding nonconforming floating-point numbers, also known as IEEE 754 exceptional values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NonConformingFloatEncodingStrategy
```

## Overview

The IEEE 754 floating-point specification defines exceptional values, which include [`infinity`](../../swift/floatingpoint/infinity.md) and [`nan`](../../swift/floatingpoint/nan.md).

## Topics

### Exceptional Values

- [`JSONEncoder.NonConformingFloatEncodingStrategy.convertToString(positiveInfinity:negativeInfinity:nan:)`](nonconformingfloatencodingstrategy-swift.enum/converttostring(positiveinfinity_negativeinfinity_nan_)~cb5d46.md) — The strategy that encodes exceptional floating-point values from a specified string representation.
- [`JSONEncoder.NonConformingFloatEncodingStrategy.throw`](nonconformingfloatencodingstrategy-swift.enum/throw.md) — The strategy that throws an error upon encoding an exceptional floating-point value.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Encoding Exceptional Numbers

- [`nonConformingFloatEncodingStrategy`](nonconformingfloatencodingstrategy-swift.property.md) — The strategy used by an encoder when it encounters exceptional floating-point values.
