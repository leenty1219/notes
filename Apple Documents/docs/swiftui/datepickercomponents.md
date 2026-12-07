---
title: "DatePickerComponents"
path: /documentation/swiftui/datepickercomponents
url: https://developer.apple.com/documentation/swiftui/datepickercomponents
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+"
---

# DatePickerComponents

*Structure*

The date and time components that a date picker shows.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 10.0+

```swift
struct DatePickerComponents
```

## Overview

Pass a value of this type as the `displayedComponents` argument of a [`DatePicker`](datepicker.md) initializer to choose which parts of a date someone can edit. Combine options to show more than one group.

```swift
DatePicker(
    "Departure",
    selection: $departure,
    displayedComponents: [.hourAndMinute, .date]
)
```

A picker shows `[.hourAndMinute, .date]` unless you choose otherwise. Each option respects the current locale, so [`date`](datepickercomponents/date.md) orders the day, month, and year the way the person’s region expects.

## Topics

### Getting date picker components

- [`date`](datepickercomponents/date.md) — Displays day, month, and year based on the locale
- [`hourAndMinute`](datepickercomponents/hourandminute.md) — Displays hour and minute components based on the locale
- [`hourMinuteAndSecond`](datepickercomponents/hourminuteandsecond.md) — Displays hour, minute and second components based on the locale

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Setting date picker components

- [`DatePicker.Components`](datepicker/components.md)
