---
title: "EKCalendarChooserSelectionStyle"
path: /documentation/eventkitui/ekcalendarchooserselectionstyle
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooserselectionstyle
kind: enum
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKCalendarChooserSelectionStyle

*Enumeration*

Indicates whether users may select a single calendar, or multiple calendars.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
enum EKCalendarChooserSelectionStyle
```

## Topics

### Constants

- [`EKCalendarChooserSelectionStyle.single`](ekcalendarchooserselectionstyle/single.md) — A style that limits users to selecting a single calendar.
- [`EKCalendarChooserSelectionStyle.multiple`](ekcalendarchooserselectionstyle/multiple.md) — A style that lets users select multiple calendars.

### Initializers

- [`init(rawValue:)`](ekcalendarchooserselectionstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Selecting a Calendar Type

- [`selectedCalendars`](ekcalendarchooser/selectedcalendars.md) — The calendars selected by the user.
- [`selectionStyle`](ekcalendarchooser/selectionstyle.md) — Determines whether to allow selection of multiple calendars.
- [`EKCalendarChooserDisplayStyle`](ekcalendarchooserdisplaystyle.md) — Indicates whether to display all calendars or writable calendars only.
