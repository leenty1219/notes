---
title: "dateDecodingStrategy"
path: /documentation/foundation/jsondecoder/datedecodingstrategy-swift.property
url: https://developer.apple.com/documentation/foundation/jsondecoder/datedecodingstrategy-swift.property
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateDecodingStrategy

*Instance Property*

The strategy used when decoding dates from part of a JSON object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dateDecodingStrategy: JSONDecoder.DateDecodingStrategy { get set }
```

## Discussion

The default strategy is the [`JSONDecoder.DateDecodingStrategy.deferredToDate`](datedecodingstrategy-swift.enum/deferredtodate.md) strategy.

## See Also

### Decoding Dates

- [`JSONDecoder.DateDecodingStrategy`](datedecodingstrategy-swift.enum.md) — The strategies available for formatting dates when decoding them from JSON.
