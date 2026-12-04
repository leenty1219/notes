---
title: "defaultDigitsNoAMPM"
path: /documentation/foundation/date/formatstyle/symbol/hour/defaultdigitsnoampm
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/hour/defaultdigitsnoampm
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# defaultDigitsNoAMPM

*Type Property*

Custom format style portraying the minimum number of digits that represents the numeric hour.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var defaultDigitsNoAMPM: Date.FormatStyle.Symbol.Hour { get }
```

## Discussion

This style doesn’t include the day period symbol (a.m. or p.m.). For example, `1`, `11`.

## See Also

### Modifying an Hour

- [`twoDigitsNoAMPM`](twodigitsnoampm.md) — Custom format style portraying the numeric hour using two digits. *(deprecated)*
- [`conversationalDefaultDigits(amPM:)`](conversationaldefaultdigits(ampm_)~6eb7cc.md) — Custom format style portraying the minimum number of digits that represents the hour and locale-dependent conversational day period formats.
- [`conversationalTwoDigits(amPM:)`](conversationaltwodigits(ampm_)~e06070.md) — Custom format style portraying two digits that represent the hour and locale-dependent conversational day period formats.
- [`defaultDigits(amPM:)`](defaultdigits(ampm_)~d8d910.md) — Custom format style portraying the minimum number of digits that represents the hour and locale-dependent day period formats.
- [`twoDigits(amPM:)`](twodigits(ampm_)~21a362.md) — Custom format style portraying two digits that represent the hour and locale-dependent day period formats.
