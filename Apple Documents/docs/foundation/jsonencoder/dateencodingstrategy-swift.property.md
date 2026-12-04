---
title: "dateEncodingStrategy"
path: /documentation/foundation/jsonencoder/dateencodingstrategy-swift.property
url: https://developer.apple.com/documentation/foundation/jsonencoder/dateencodingstrategy-swift.property
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dateEncodingStrategy

*Instance Property*

The strategy used when encoding dates as part of a JSON object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dateEncodingStrategy: JSONEncoder.DateEncodingStrategy { get set }
```

## Discussion

The default strategy is the [`JSONEncoder.DateEncodingStrategy.deferredToDate`](dateencodingstrategy-swift.enum/deferredtodate.md) strategy.

## See Also

### Encoding Dates

- [`JSONEncoder.DateEncodingStrategy`](dateencodingstrategy-swift.enum.md) — The formatting strategies available for formatting dates when encoding a date as JSON.
