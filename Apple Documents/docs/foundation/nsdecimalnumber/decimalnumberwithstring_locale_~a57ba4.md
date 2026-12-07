---
title: "decimalNumberWithString:locale:"
path: /documentation/foundation/nsdecimalnumber/decimalnumberwithstring:locale:
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/decimalnumberwithstring:locale:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decimalNumberWithString:locale:

*Type Method*

Creates a decimal number whose value is equivalent to that in a given numeric string, interpreted using a given locale.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSDecimalNumber *) decimalNumberWithString:(NSString *) numberValue locale:(id) locale;
```

## Parameters

- `numberValue`: A numeric string.

  Besides digits, `numberValue` can include an initial `+` or `–`; a single `E` or `e`, to indicate the exponent of a number in scientific notation; and a single decimal separator character to divide the fractional from the integral part of the number.
- `locale`: A dictionary that defines the locale (specifically the [`decimalSeparator`](../nslocale/key/decimalseparator.md)) to use to interpret the number in `numberValue`.

## Discussion

The `locale` parameter determines whether the [`decimalSeparator`](../nslocale/key/decimalseparator.md) is a period (like in the United States) or a comma (like in France).

The following strings show examples of acceptable values for `numberValue`:

- `2500.6` (or `2500,6`, depending on locale)
- `–2500.6` (or `–2500,6`)
- `–2.5006e3` (or `–2,5006e3`)
- `–2.5006E3` (or `–2,5006E3`)

The following strings are unacceptable:

- `2,500.6`
- `2500 3/5`
- `2.5006x10e3`
- `two thousand five hundred and six tenths`

## See Also

### Creating a Decimal Number

- [`decimalNumberWithDecimal:`](decimalnumberwithdecimal_~42662d.md) — Creates and returns a decimal number equivalent to a given decimal structure.
- [`decimalNumberWithMantissa:exponent:isNegative:`](decimalnumberwithmantissa_exponent_isnegative_~986e30.md) — Creates and returns a decimal number equivalent to the number specified by the arguments.
- [`decimalNumberWithString:`](decimalnumberwithstring_~d17ad1.md) — Creates a decimal number whose value is equivalent to that in a given numeric string.
- [`one`](one.md) — A decimal number equivalent to the number 1.0.
- [`zero`](zero.md) — A decimal number equivalent to the number 0.0.
- [`notANumber`](notanumber.md) — A decimal number that specifies no number.
