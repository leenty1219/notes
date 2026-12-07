---
title: "isoCurrencyCodes"
path: /documentation/foundation/nslocale/isocurrencycodes
url: https://developer.apple.com/documentation/foundation/nslocale/isocurrencycodes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isoCurrencyCodes

*Type Property*

The list of known currency codes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var isoCurrencyCodes: [String] { get }
```

## Discussion

Not all currency codes have supporting locale data in the system.

## See Also

### Getting Known Identifiers and Codes

- [`availableLocaleIdentifiers`](availablelocaleidentifiers.md) — The list of locale identifiers available on the system.
- [`isoCountryCodes`](isocountrycodes.md) — The list of known country or region codes.
- [`isoLanguageCodes`](isolanguagecodes.md) — The list of known language codes.
- [`commonISOCurrencyCodes`](commonisocurrencycodes.md) — A list of commonly encountered currency codes.
