---
title: "never"
path: /documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/never
url: https://developer.apple.com/documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/never
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# never

*Type Property*

A strategy to never show the sign.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var never: CurrencyFormatStyleConfiguration.SignDisplayStrategy { get }
```

## See Also

### Specifying sign display strategy

- [`automatic`](automatic.md) — A strategy to automatically configure sign display.
- [`accounting`](accounting.md) — A sign display strategy to use accounting principles.
- [`accountingAlways(showZero:)`](accountingalways(showzero_)~3d709f.md) — A sign display strategy to use accounting principles, with a configurable behavior for handling zero values.
- [`always(showZero:)`](always(showzero_)~fd91cd.md) — A sign display strategy to always show the sign, with a configurable behavior for handling zero values.
