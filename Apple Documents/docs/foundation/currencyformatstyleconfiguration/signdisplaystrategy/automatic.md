---
title: "automatic"
path: /documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/automatic
url: https://developer.apple.com/documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy/automatic
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# automatic

*Type Property*

A strategy to automatically configure sign display.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var automatic: CurrencyFormatStyleConfiguration.SignDisplayStrategy { get }
```

## See Also

### Specifying sign display strategy

- [`never`](never.md) — A strategy to never show the sign.
- [`accounting`](accounting.md) — A sign display strategy to use accounting principles.
- [`accountingAlways(showZero:)`](accountingalways(showzero_)~3d709f.md) — A sign display strategy to use accounting principles, with a configurable behavior for handling zero values.
- [`always(showZero:)`](always(showzero_)~fd91cd.md) — A sign display strategy to always show the sign, with a configurable behavior for handling zero values.
