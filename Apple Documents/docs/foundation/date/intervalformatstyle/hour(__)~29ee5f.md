---
title: "hour(_:)"
path: /documentation/foundation/date/intervalformatstyle/hour(_:)
url: https://developer.apple.com/documentation/foundation/date/intervalformatstyle/hour(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# hour(_:)

*Instance Method*

Modifies the date interval format style to use the specified hour format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func hour(_ format: Date.IntervalFormatStyle.Symbol.Hour = .defaultDigits(amPM: .abbreviated)) -> Date.IntervalFormatStyle
```

## Parameters

- `format`: The hour format style to apply to the date interval format style.

## Return Value

A date interval format style that includes the specified hour style.

## Discussion

The values of `Date.FormatStyle.Symbol.Hour` are `defaultDigitsNoAMPM` and `twoDigitsNoAMPM`.

The static methods that return [`Date.FormatStyle.Symbol.Hour`](../formatstyle/symbol/hour.md) objects include [`conversationalDefaultDigits(amPM:)`](../formatstyle/symbol/hour/conversationaldefaultdigits(ampm_)~6eb7cc.md), [`conversationalTwoDigits(amPM:)`](../formatstyle/symbol/hour/conversationaltwodigits(ampm_)~e06070.md), and [`defaultDigits(amPM:)`](../formatstyle/symbol/hour/defaultdigits(ampm_)~d8d910.md).

This example shows a variety of [`Date.FormatStyle.Symbol.Hour`](../formatstyle/symbol/hour.md) format styles for a date interval:

```swift
if let today = Calendar.current.date(byAdding: .day, value: -140, to: Date()),
   let sevenDaysBeforeToday = Calendar.current.date(byAdding: .day, value: -7, to: today) {

    // Create a Range<Date>.
    let weekBefore = sevenDaysBeforeToday..<today

    print(weekBefore.formatted(.interval.minute()))
    print(weekBefore.formatted(.interval.day().minute().hour()))
    print(weekBefore.formatted(.interval.day().month().minute().hour(.defaultDigitsNoAMPM)))
    print(weekBefore.formatted(.interval.day().month().minute().hour(.conversationalDefaultDigits(amPM: .wide))))
    print(weekBefore.formatted(.interval.day().month().minute().hour(.conversationalDefaultDigits(amPM: .narrow))))
}
// 2/5/2021, 9 – 2/12/2021, 9
// 5, 7:09 AM – 12, 7:09 AM
// Feb 5, 07:09 – Feb 12, 07:09
// Feb 5, 7:09 AM – Feb 12, 7:09 AM
// Feb 5, 7:09 a – Feb 12, 7:09 a

```

## See Also

### Modifying Date Interval Format Styles

- [`day()`](day().md) — Modifies the date interval format style to include the day.
- [`minute()`](minute().md) — Modifies the date interval format style to include the minutes.
- [`month(_:)`](month(__)~fd0916.md) — Modifies the date interval format style to include the month.
- [`second()`](second().md) — Modifies the date interval format style to include the seconds.
- [`weekday(_:)`](weekday(__)~eb766e.md) — Modifies the date interval format style to include the specified weekday style.
- [`year()`](year().md) — Modifies the date interval format style to include the year.
