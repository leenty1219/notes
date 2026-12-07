---
title: "internationalCurrencySymbol"
path: /documentation/foundation/numberformatter/internationalcurrencysymbol
url: https://developer.apple.com/documentation/foundation/numberformatter/internationalcurrencysymbol
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# internationalCurrencySymbol

*Instance Property*

The international currency symbol used by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var internationalCurrencySymbol: String! { get set }
```

## Discussion

A region typically has a local currency symbol and an international currency symbol. The local symbol is used within the region, while the international currency symbol is used in international contexts to specify that region’s currency unambiguously. The international currency symbol is often represented by a Unicode code point.

## See Also

### Configuring the Format of Currency

- [`currencySymbol`](currencysymbol.md) — The string used by the receiver as a local currency symbol.
- [`currencyCode`](currencycode.md) — The receiver’s currency code.
- [`currencyGroupingSeparator`](currencygroupingseparator.md) — The currency grouping separator for the receiver.
