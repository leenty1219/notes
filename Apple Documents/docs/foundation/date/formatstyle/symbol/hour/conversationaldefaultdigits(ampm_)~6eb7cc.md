---
title: "conversationalDefaultDigits(amPM:)"
path: /documentation/foundation/date/formatstyle/symbol/hour/conversationaldefaultdigits(ampm:)
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/hour/conversationaldefaultdigits(ampm:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# conversationalDefaultDigits(amPM:)

*Type Method*

Custom format style portraying the minimum number of digits that represents the hour and locale-dependent conversational day period formats.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func conversationalDefaultDigits(amPM: Date.FormatStyle.Symbol.Hour.AMPMStyle) -> Date.FormatStyle.Symbol.Hour
```

## Parameters

- `amPM`: Specifies the format of the day period representation.

## Return Value

An hour format style customized according to the specified day period format style and the given locale.

## Discussion

This format may include the day period symbol (a.m. or p.m.), depending on locale, and can include conversational period formats. For example, `7a` (`narrow`), `7AM` (`abbreviated`), `7A.M.` (`wide`).

## See Also

### Modifying an Hour

- [`defaultDigitsNoAMPM`](defaultdigitsnoampm.md) — Custom format style portraying the minimum number of digits that represents the numeric hour. *(deprecated)*
- [`twoDigitsNoAMPM`](twodigitsnoampm.md) — Custom format style portraying the numeric hour using two digits. *(deprecated)*
- [`conversationalTwoDigits(amPM:)`](conversationaltwodigits(ampm_)~e06070.md) — Custom format style portraying two digits that represent the hour and locale-dependent conversational day period formats.
- [`defaultDigits(amPM:)`](defaultdigits(ampm_)~d8d910.md) — Custom format style portraying the minimum number of digits that represents the hour and locale-dependent day period formats.
- [`twoDigits(amPM:)`](twodigits(ampm_)~21a362.md) — Custom format style portraying two digits that represent the hour and locale-dependent day period formats.
