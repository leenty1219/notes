---
title: "thousandSeparator"
path: /documentation/foundation/numberformatter/thousandseparator
url: https://developer.apple.com/documentation/foundation/numberformatter/thousandseparator
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# thousandSeparator

*Instance Property*

The character the receiver uses as a thousand separator.

**Availability:** macOS 10.0+

```swift
var thousandSeparator: String! { get set }
```

## Discussion

If you don’t have thousand separators enabled through any other means (such as [`format`](format.md)), using this method enables them.

### Special Considerations

This method is for use with formatters using `NSNumberFormatterBehavior10_0` behavior.

## See Also

### Configuring Separators and Grouping Size

- [`groupingSeparator`](groupingseparator.md) — The string used by the receiver for a grouping separator.
- [`usesGroupingSeparator`](usesgroupingseparator.md) — Determines whether the receiver displays the group separator.
- [`hasThousandSeparators`](hasthousandseparators.md) — Determines whether the receiver uses thousand separators.
- [`decimalSeparator`](decimalseparator.md) — The character the receiver uses as a decimal separator.
- [`alwaysShowsDecimalSeparator`](alwaysshowsdecimalseparator.md) — Determines whether the receiver always shows the decimal separator, even for integer numbers.
- [`currencyDecimalSeparator`](currencydecimalseparator.md) — The string used by the receiver as a currency decimal separator.
- [`groupingSize`](groupingsize.md) — The grouping size of the receiver.
- [`secondaryGroupingSize`](secondarygroupingsize.md) — The secondary grouping size of the receiver.
