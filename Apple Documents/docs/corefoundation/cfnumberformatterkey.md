---
title: "CFNumberFormatterKey"
path: /documentation/corefoundation/cfnumberformatterkey
url: https://developer.apple.com/documentation/corefoundation/cfnumberformatterkey
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterKey

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFNumberFormatterKey
```

## Topics

### Type Properties

- [`alwaysShowDecimalSeparator`](cfnumberformatterkey/alwaysshowdecimalseparator.md) — Specifies if the result of converting a value to a string should always contain the decimal separator, even if the number is an integer.
- [`currencyCode`](cfnumberformatterkey/currencycode.md) — Specifies the currency code, a `CFString` object.
- [`currencyDecimalSeparator`](cfnumberformatterkey/currencydecimalseparator.md) — Specifies the currency decimal separator, a `CFString` object.
- [`currencyGroupingSeparator`](cfnumberformatterkey/currencygroupingseparator.md) — Specifies the grouping symbol to use when placing a currency value within a string, a `CFString` object.
- [`currencySymbol`](cfnumberformatterkey/currencysymbol.md) — Specifies the symbol for the currency, a `CFString` object.
- [`decimalSeparator`](cfnumberformatterkey/decimalseparator.md) — Specifies the decimal separator, a `CFString` object.
- [`defaultFormat`](cfnumberformatterkey/defaultformat.md) — The original format string for the formatter (given the date and time style and locale specified at creation), a `CFString` object.
- [`exponentSymbol`](cfnumberformatterkey/exponentsymbol.md) — Specifies the exponent symbol (“E” or “e”) in the scientific notation of numbers (for example, as in `1.0e+56`), a `CFString` object.
- [`formatWidth`](cfnumberformatterkey/formatwidth.md) — Specifies the width of a formatted number within a string that is either left justified or right justified based on the value of [`paddingPosition`](cfnumberformatterkey/paddingposition.md), a `CFNumber` object.
- [`groupingSeparator`](cfnumberformatterkey/groupingseparator.md) — Specifies the grouping separator, a `CFString` object.
- [`groupingSize`](cfnumberformatterkey/groupingsize.md) — Specifies how often the “thousands” or grouping separator appears, as in “10,000,000”, a `CFNumber` object.
- [`infinitySymbol`](cfnumberformatterkey/infinitysymbol.md) — Specifies the string that is used to represent the symbol for infinity, a `CFString` object.
- [`internationalCurrencySymbol`](cfnumberformatterkey/internationalcurrencysymbol.md) — Specifies the international currency symbol to use when placing a formatted number within a string, a `CFString` object.
- [`isLenient`](cfnumberformatterkey/islenient.md) — Specifies whether the formatter is lenient, a`CFBoolean` object.
- [`maxFractionDigits`](cfnumberformatterkey/maxfractiondigits.md) — Specifies the maximum number of digits after a decimal point, a `CFNumber` object.
- [`maxIntegerDigits`](cfnumberformatterkey/maxintegerdigits.md) — Specifies the maximum number of integer digits before a decimal point, a `CFNumber` object.
- [`maxSignificantDigits`](cfnumberformatterkey/maxsignificantdigits.md) — Specifies the maximum number of significant digits to use, a`CFNumber` object.
- [`minFractionDigits`](cfnumberformatterkey/minfractiondigits.md) — Specifies the minimum number of digits after a decimal point, a `CFNumber` object.
- [`minIntegerDigits`](cfnumberformatterkey/minintegerdigits.md) — Specifies the minimum number of integer digits before a decimal point, a `CFNumber` object.
- [`minSignificantDigits`](cfnumberformatterkey/minsignificantdigits.md) — Specifies the minimum number of significant digits to use, a`CFNumber` object.
- [`minusSign`](cfnumberformatterkey/minussign.md) — Specifies the symbol for the minus sign, a `CFString` object.
- [`multiplier`](cfnumberformatterkey/multiplier.md) — Specifies the multiplier to use when placing a formatted number within a string, a `CFNumber` object.
- [`naNSymbol`](cfnumberformatterkey/nansymbol.md) — Specifies the string that is used to represent NaN (“not a number”) when values are converted to strings, a `CFString` object.
- [`negativePrefix`](cfnumberformatterkey/negativeprefix.md) — Specifies the minus sign prefix symbol to use when placing a formatted number within a string, a `CFString` object.
- [`negativeSuffix`](cfnumberformatterkey/negativesuffix.md) — Specifies the minus sign suffix symbol to use when placing a formatted number within a string, a `CFString` object.
- [`paddingCharacter`](cfnumberformatterkey/paddingcharacter.md) — Specifies the padding character to use when placing a formatted number within a string, a `CFString` object.
- [`paddingPosition`](cfnumberformatterkey/paddingposition.md) — Specifies the position of a formatted number within a string, a `CFNumber` object.
- [`perMillSymbol`](cfnumberformatterkey/permillsymbol.md) — Specifies the per mill (1/1000) symbol to use when placing a formatted number within a string, a `CFString` object.
- [`percentSymbol`](cfnumberformatterkey/percentsymbol.md) — Specifies the string that is used to represent the percent symbol, a `CFString` object.
- [`plusSign`](cfnumberformatterkey/plussign.md) — Specifies the symbol for the plus sign, a `CFString` object.
- [`positivePrefix`](cfnumberformatterkey/positiveprefix.md) — Specifies the plus sign prefix symbol to use when placing a formatted number within a string, a `CFString` object.
- [`positiveSuffix`](cfnumberformatterkey/positivesuffix.md) — Specifies the plus sign suffix symbol to use when placing a formatted number within a string, a `CFString` object.
- [`roundingIncrement`](cfnumberformatterkey/roundingincrement.md) — Specifies a positive rounding increment, or `0.0` to disable rounding, a `CFNumber` object.
- [`roundingMode`](cfnumberformatterkey/roundingmode.md) — Specifies how the last digit is rounded, as when `3.1415926535…` is rounded to three decimal places, as in `3.142`. See [`CFNumberFormatterRoundingMode`](cfnumberformatterroundingmode.md) for possible values.
- [`secondaryGroupingSize`](cfnumberformatterkey/secondarygroupingsize.md) — Specifies how often the secondary grouping separator appears, a `CFNumber` object.
- [`useGroupingSeparator`](cfnumberformatterkey/usegroupingseparator.md) — Specifies if the grouping separator should be used, a `CFBoolean` object.
- [`useSignificantDigits`](cfnumberformatterkey/usesignificantdigits.md) — Specifies the whether the formatter uses significant digits, a `CFBoolean` object.
- [`zeroSymbol`](cfnumberformatterkey/zerosymbol.md) — Specifies the string that is used to represent zero, a `CFString` object.
- [`minGroupingDigits`](cfnumberformatterkey/mingroupingdigits.md)

### Initializers

- [`init(rawValue:)`](cfnumberformatterkey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFDateFormatterKey`](cfdateformatterkey.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFLocaleKey`](cflocalekey.md)
- [`CFNotificationName`](cfnotificationname.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
