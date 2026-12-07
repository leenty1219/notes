---
title: "dataDecodingStrategy"
path: /documentation/foundation/jsondecoder/datadecodingstrategy-swift.property
url: https://developer.apple.com/documentation/foundation/jsondecoder/datadecodingstrategy-swift.property
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataDecodingStrategy

*Instance Property*

The strategy that a decoder uses to decode raw data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dataDecodingStrategy: JSONDecoder.DataDecodingStrategy { get set }
```

## Discussion

The default strategy is the [`JSONDecoder.DataDecodingStrategy.base64`](datadecodingstrategy-swift.enum/base64.md) strategy.

## See Also

### Decoding Raw Data

- [`JSONDecoder.DataDecodingStrategy`](datadecodingstrategy-swift.enum.md) — The strategies for decoding raw data.
