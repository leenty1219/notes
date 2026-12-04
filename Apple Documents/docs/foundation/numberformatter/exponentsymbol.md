---
title: "exponentSymbol"
path: /documentation/foundation/numberformatter/exponentsymbol
url: https://developer.apple.com/documentation/foundation/numberformatter/exponentsymbol
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# exponentSymbol

*Instance Property*

The string used to represent an exponent symbol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var exponentSymbol: String! { get set }
```

## Discussion

By default, this property is set to the latin capital letter e (E).

The exponent symbol is the “E” or “e” in the scientific notation of numbers, as in “1.0E+42”.

## See Also

### Related Documentation

- [`NumberFormatter.Style.scientific`](style/scientific.md) — A scientific style format.

### Configuring Numeric Symbols

- [`percentSymbol`](percentsymbol.md) — The string used to represent a percent symbol.
- [`perMillSymbol`](permillsymbol.md) — The string used to represent a per-mill (per-thousand) symbol.
- [`minusSign`](minussign.md) — The string used to represent a minus sign.
- [`plusSign`](plussign.md) — The string used to represent a plus sign.
- [`zeroSymbol`](zerosymbol.md) — The string used to represent a zero value.
- [`nilSymbol`](nilsymbol.md) — The string used to represent a `nil` value.
- [`notANumberSymbol`](notanumbersymbol.md) — The string used to represent a NaN (“not a number”) value.
- [`negativeInfinitySymbol`](negativeinfinitysymbol.md) — The string used to represent a negative infinity symbol.
- [`positiveInfinitySymbol`](positiveinfinitysymbol.md) — The string used to represent a positive infinity symbol.
