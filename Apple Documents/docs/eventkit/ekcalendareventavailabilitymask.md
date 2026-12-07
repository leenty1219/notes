---
title: "EKCalendarEventAvailabilityMask"
path: /documentation/eventkit/ekcalendareventavailabilitymask
url: https://developer.apple.com/documentation/eventkit/ekcalendareventavailabilitymask
kind: struct
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKCalendarEventAvailabilityMask

*Structure*

A bitmask indicating the event availability settings that the calendar can support.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct EKCalendarEventAvailabilityMask
```

## Topics

### Initializers

- [`init(rawValue:)`](ekcalendareventavailabilitymask/init(rawvalue_)~856649.md) — Creates a calendar event availability mask with the specified raw value.

### Type Properties

- [`busy`](ekcalendareventavailabilitymask/busy.md) — The calendar supports the busy event availability setting.
- [`free`](ekcalendareventavailabilitymask/free.md) — The calendar supports the free event availability setting.
- [`tentative`](ekcalendareventavailabilitymask/tentative.md) — The calendar supports the tentative event availability setting.
- [`unavailable`](ekcalendareventavailabilitymask/unavailable.md) — The calendar supports the unavailable event availability setting.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing Calendar Properties

- [`EKCalendarType`](ekcalendartype.md) — Possible calendar types.
- [`allowsContentModifications`](ekcalendar/allowscontentmodifications.md) — A Boolean value that indicates whether you can add, edit, and delete items in the calendar.
- [`cgColor`](ekcalendar/cgcolor.md) — The calendar’s color.
- [`color`](ekcalendar/color.md) — The calendar’s color.
- [`isImmutable`](ekcalendar/isimmutable.md) — A Boolean value indicating whether the calendar’s properties can be edited or deleted.
- [`title`](ekcalendar/title.md) — The calendar’s title.
- [`type`](ekcalendar/type.md) — The calendar’s type.
- [`allowedEntityTypes`](ekcalendar/allowedentitytypes.md) — The entity types this calendar can contain.
- [`source`](ekcalendar/source.md) — The source object representing the account to which this calendar belongs.
- [`isSubscribed`](ekcalendar/issubscribed.md) — A Boolean value indicating whether the calendar is a subscribed calendar.
- [`supportedEventAvailabilities`](ekcalendar/supportedeventavailabilities.md) — The event availability settings supported by this calendar, as indicated by a bitmask.
- [`calendarIdentifier`](ekcalendar/calendaridentifier.md) — A unique identifier for the calendar.
- [`DATETIME_COMPONENTS_DO_NOT_USE()`](datetime_components_do_not_use().md) — A deprecated function. *(deprecated)*
- [`DATE_COMPONENTS_DO_NOT_USE()`](date_components_do_not_use().md) — A deprecated function. *(deprecated)*
