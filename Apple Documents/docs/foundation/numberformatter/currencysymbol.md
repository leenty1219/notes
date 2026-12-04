---
title: "currencySymbol"
path: /documentation/foundation/numberformatter/currencysymbol
url: https://developer.apple.com/documentation/foundation/numberformatter/currencysymbol
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# currencySymbol

*Instance Property*

The string used by the receiver as a local currency symbol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var currencySymbol: String! { get set }
```

## Discussion

A region typically has a local currency symbol and an international currency symbol. The local symbol is used within the region, while the international currency symbol is used in international contexts to specify that region’s currency unambiguously. The local currency symbol is often represented by a Unicode code point.

## See Also

### Configuring the Format of Currency

- [`currencyCode`](currencycode.md) — The receiver’s currency code.
- [`internationalCurrencySymbol`](internationalcurrencysymbol.md) — The international currency symbol used by the receiver.
- [`currencyGroupingSeparator`](currencygroupingseparator.md) — The currency grouping separator for the receiver.
