---
title: "year()"
path: /documentation/foundation/date/intervalformatstyle/year()
url: https://developer.apple.com/documentation/foundation/date/intervalformatstyle/year()
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# year()

*Instance Method*

Modifies the date interval format style to include the year.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func year() -> Date.IntervalFormatStyle
```

## Return Value

A date interval format style that includes the year.

## Discussion

Use a combination of modifier instance methods to customize the format of the date interval. The following example shows several combinations of year, month, and day components in the date interval:

```swift
if let today = Calendar.current.date(byAdding: .day, value: -140, to: Date()),
   let sevenDaysBeforeToday = Calendar.current.date(byAdding: .day, value: -7, to: today) {

    // Create a Range<Date>.
    let weekBefore = sevenDaysBeforeToday..<today

    print(weekBefore.formatted(.interval))
    print(weekBefore.formatted(.interval.day()))
    print(weekBefore.formatted(.interval.day().month(.defaultDigits)))
    print(weekBefore.formatted(.interval.day().month(.wide).year()))
}
// 2/5/21, 6:37 AM – 2/12/21, 6:37 AM
// 5 – 12
// 2/5 – 2/12
// February 5 – 12, 2021
```

## See Also

### Modifying Date Interval Format Styles

- [`day()`](day().md) — Modifies the date interval format style to include the day.
- [`hour(_:)`](hour(__)~29ee5f.md) — Modifies the date interval format style to use the specified hour format style.
- [`minute()`](minute().md) — Modifies the date interval format style to include the minutes.
- [`month(_:)`](month(__)~fd0916.md) — Modifies the date interval format style to include the month.
- [`second()`](second().md) — Modifies the date interval format style to include the seconds.
- [`weekday(_:)`](weekday(__)~eb766e.md) — Modifies the date interval format style to include the specified weekday style.
