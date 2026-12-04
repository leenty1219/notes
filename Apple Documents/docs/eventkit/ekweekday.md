---
title: "EKWeekday"
path: /documentation/eventkit/ekweekday
url: https://developer.apple.com/documentation/eventkit/ekweekday
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKWeekday

*Enumeration*

The day of the week.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
@frozen enum EKWeekday
```

## Topics

### Constants

- [`EKWeekday.sunday`](ekweekday/sunday.md) — The value for Sunday.
- [`EKWeekday.monday`](ekweekday/monday.md) — The value for Monday.
- [`EKWeekday.tuesday`](ekweekday/tuesday.md) — The value for Tuesday.
- [`EKWeekday.wednesday`](ekweekday/wednesday.md) — The value for Wednesday.
- [`EKWeekday.thursday`](ekweekday/thursday.md) — The value for Thursday.
- [`EKWeekday.friday`](ekweekday/friday.md) — The value for Friday.
- [`EKWeekday.saturday`](ekweekday/saturday.md) — The value for Saturday.

### Deprecated

- [`EKSunday`](ekweekday/eksunday.md) — The value for Sunday. *(deprecated)*
- [`EKMonday`](ekweekday/ekmonday.md) — The value for Monday. *(deprecated)*
- [`EKTuesday`](ekweekday/ektuesday.md) — The value for Tuesday. *(deprecated)*
- [`EKWednesday`](ekweekday/ekwednesday.md) — The value for Wednesday. *(deprecated)*
- [`EKThursday`](ekweekday/ekthursday.md) — The value for Thursday. *(deprecated)*
- [`EKFriday`](ekweekday/ekfriday.md) — The value for Friday. *(deprecated)*
- [`EKSaturday`](ekweekday/eksaturday.md) — The value for Saturday. *(deprecated)*

### Initializers

- [`init(rawValue:)`](ekweekday/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Day of the Week

- [`init(_:)`](ekrecurrencedayofweek/init(__)~00a2b9.md) — Creates and returns a day of the week with a given day.
- [`init(_:weekNumber:)`](ekrecurrencedayofweek/init(__weeknumber_)~7bc121.md) — Creates and returns an autoreleased day of the week with a given day and week number.
- [`init(dayOfTheWeek:weekNumber:)`](ekrecurrencedayofweek/init(dayoftheweek_weeknumber_)~2bda00.md) — Initializes and returns a day of the week with a given day and week number.
