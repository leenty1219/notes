---
title: "dataEncodingStrategy"
path: /documentation/foundation/jsonencoder/dataencodingstrategy-swift.property
url: https://developer.apple.com/documentation/foundation/jsonencoder/dataencodingstrategy-swift.property
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataEncodingStrategy

*Instance Property*

The strategy that an encoder uses to encode raw data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dataEncodingStrategy: JSONEncoder.DataEncodingStrategy { get set }
```

## Discussion

The default strategy is the [`JSONEncoder.DataEncodingStrategy.base64`](dataencodingstrategy-swift.enum/base64.md) strategy.

## See Also

### Encoding Raw Data

- [`JSONEncoder.DataEncodingStrategy`](dataencodingstrategy-swift.enum.md) — The strategies for encoding raw data.
