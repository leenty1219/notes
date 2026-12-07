---
title: "maximumIntegerDigits"
path: /documentation/foundation/numberformatter/maximumintegerdigits
url: https://developer.apple.com/documentation/foundation/numberformatter/maximumintegerdigits
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# maximumIntegerDigits

*Instance Property*

The maximum number of digits before the decimal separator.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var maximumIntegerDigits: Int { get set }
```

## Discussion

By default, this property is set to `42`.

The following code demonstrates the effect of setting [`maximumIntegerDigits`](maximumintegerdigits.md) when formatting a number:

```swift
var numberFormatter = NumberFormatter()

numberFormatter.maximumIntegerDigits = 42 // default
numberFormatter.string(from: 12345) // 12345

numberFormatter.maximumIntegerDigits = 3
numberFormatter.string(from: 12345) // 345
```

## See Also

### Configuring Integer and Fraction Digits

- [`minimumIntegerDigits`](minimumintegerdigits.md) — The minimum number of digits before the decimal separator.
- [`minimumFractionDigits`](minimumfractiondigits.md) — The minimum number of digits after the decimal separator.
- [`maximumFractionDigits`](maximumfractiondigits.md) — The maximum number of digits after the decimal separator.
