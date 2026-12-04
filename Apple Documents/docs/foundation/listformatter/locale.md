---
title: "locale"
path: /documentation/foundation/listformatter/locale
url: https://developer.apple.com/documentation/foundation/listformatter/locale
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# locale

*Instance Property*

The locale to use when formatting items in the list.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var locale: Locale! { get set }
```

## Discussion

The default value is [`autoupdatingCurrent`](../nslocale/autoupdatingcurrent.md). If you set this property to `nil`, the formatter resets to using [`autoupdatingCurrent`](../nslocale/autoupdatingcurrent.md).

## See Also

### Configuring Formatter Options

- [`itemFormatter`](itemformatter.md) — An object that formats each item in the list.
