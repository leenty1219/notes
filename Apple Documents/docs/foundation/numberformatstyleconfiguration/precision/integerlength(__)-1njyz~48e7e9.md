---
title: "integerLength(_:)"
path: /documentation/foundation/numberformatstyleconfiguration/precision/integerlength(_:)-1njyz
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/precision/integerlength(_:)-1njyz
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# integerLength(_:)

*Type Method*

Returns a precision that constrains formatted values to a given number of allowed digits in the integer part.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func integerLength(_ length: Int) -> NumberFormatStyleConfiguration.Precision
```

## Parameters

- `length`: The number of digits to use when formatting the integer part of a number.

## Return Value

A precision that constrains formatted values to a given number of allowed digits in the integer part.

## See Also

### Precision configurations

- [`significantDigits(_:)`](significantdigits(__)-2rp7g~4cdc58.md) — Returns a precision that constrains formatted values to a range of significant digits.
- [`significantDigits(_:)`](significantdigits(__)-9dvpr~678509.md) — Returns a precision that constrains formatted values to a given number of significant digits.
- [`integerAndFractionLength(integerLimits:fractionLimits:)`](integerandfractionlength(integerlimits_fractionlimits_)~18226c.md) — Returns a precision that constrains formatted values to ranges of allowed digits in the integer and fraction parts.
- [`integerAndFractionLength(integer:fraction:)`](integerandfractionlength(integer_fraction_)~15f477.md) — Returns a precision that constrains formatted values a given number of allowed digits in the integer and fraction parts.
- [`integerLength(_:)`](integerlength(__)-u8ua~077cac.md) — Returns a precision that constrains formatted values to a range of allowed digits in the integer part.
- [`fractionLength(_:)`](fractionlength(__)-w6fk~696ce2.md) — Returns a precision that constrains formatted values to a range of allowed digits in the fraction part.
- [`fractionLength(_:)`](fractionlength(__)-3wkd9~d9809a.md) — Returns a precision that constrains formatted values to a given number of allowed digits in the fraction part.
