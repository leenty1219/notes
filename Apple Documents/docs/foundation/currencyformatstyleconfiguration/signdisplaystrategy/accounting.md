---
title: "accounting"
path: /documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/accounting
url: https://developer.apple.com/documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/accounting
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# accounting

*Type Property*

A sign display strategy to use accounting principles.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var accounting: CurrencyFormatStyleConfiguration.SignDisplayStrategy { get }
```

## Discussion

This strategy always shows the currency symbol, and shows negative values in parenthesis. Examples of this strategy include `$123`, `$0`, and `($123)`.

## See Also

### Specifying sign display strategy

- [`never`](never.md) — A strategy to never show the sign.
- [`automatic`](automatic.md) — A strategy to automatically configure sign display.
- [`accountingAlways(showZero:)`](accountingalways(showzero_)~3d709f.md) — A sign display strategy to use accounting principles, with a configurable behavior for handling zero values.
- [`always(showZero:)`](always(showzero_)~fd91cd.md) — A sign display strategy to always show the sign, with a configurable behavior for handling zero values.
