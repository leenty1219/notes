---
title: "isoCountryCodes"
path: /documentation/foundation/nslocale/isocountrycodes
url: https://developer.apple.com/documentation/foundation/nslocale/isocountrycodes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isoCountryCodes

*Type Property*

The list of known country or region codes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var isoCountryCodes: [String] { get }
```

## Discussion

Not all country or region codes have supporting locale data in the system.

## See Also

### Getting Known Identifiers and Codes

- [`availableLocaleIdentifiers`](availablelocaleidentifiers.md) — The list of locale identifiers available on the system.
- [`isoLanguageCodes`](isolanguagecodes.md) — The list of known language codes.
- [`isoCurrencyCodes`](isocurrencycodes.md) — The list of known currency codes.
- [`commonISOCurrencyCodes`](commonisocurrencycodes.md) — A list of commonly encountered currency codes.
