---
title: "url"
path: /documentation/foundation/parsestrategy/url
url: https://developer.apple.com/documentation/foundation/parsestrategy/url
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# url

*Type Property*

A parse strategy for URLs.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var url: URL.ParseStrategy { get }
```

## Discussion

Use the dot-notation form of this type property when the call point allows the use of [`URL.ParseStrategy`](../url/parsestrategy.md). Typically, you use this with the URL initializer [`init(_:strategy:)`](../url/init(__strategy_)~7ee167.md).

## See Also

### Commonly-used parsers

- [`fixed(format:timeZone:locale:)`](fixed(format_timezone_locale_)~2433a8.md) — A fixed-format date parse strategy.
- [`name`](name.md) — A parse strategy for person name components.
