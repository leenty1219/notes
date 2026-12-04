---
title: "JSONDecoder.DataDecodingStrategy"
path: /documentation/foundation/jsondecoder/datadecodingstrategy-swift.enum
url: https://developer.apple.com/documentation/foundation/jsondecoder/datadecodingstrategy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# JSONDecoder.DataDecodingStrategy

*Enumeration*

The strategies for decoding raw data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum DataDecodingStrategy
```

## Topics

### Base64 Decoding

- [`JSONDecoder.DataDecodingStrategy.base64`](datadecodingstrategy-swift.enum/base64.md) — The strategy that decodes data using Base 64 decoding.

### Custom Decoding

- [`JSONDecoder.DataDecodingStrategy.custom(_:)`](datadecodingstrategy-swift.enum/custom(__)~a275fd.md) — The strategy that decodes data using a user-defined function.

### Data Decoding

- [`JSONDecoder.DataDecodingStrategy.deferredToData`](datadecodingstrategy-swift.enum/deferredtodata.md) — The strategy that encodes data using the encoding specified by the data instance itself.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Decoding Raw Data

- [`dataDecodingStrategy`](datadecodingstrategy-swift.property.md) — The strategy that a decoder uses to decode raw data.
