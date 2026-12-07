---
title: "EKCalendarType"
path: /documentation/eventkit/ekcalendartype
url: https://developer.apple.com/documentation/eventkit/ekcalendartype
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKCalendarType

*Enumeration*

Possible calendar types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKCalendarType
```

## Topics

### Constants

- [`EKCalendarType.local`](ekcalendartype/local.md) — A local calendar.
- [`EKCalendarType.calDAV`](ekcalendartype/caldav.md) — A CalDAV or iCloud calendar.
- [`EKCalendarType.exchange`](ekcalendartype/exchange.md) — An Exchange calendar.
- [`EKCalendarType.subscription`](ekcalendartype/subscription.md) — A locally subscribed calendar.
- [`EKCalendarType.birthday`](ekcalendartype/birthday.md) — A birthday calendar.

### Initializers

- [`init(rawValue:)`](ekcalendartype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Calendar Properties

- [`EKCalendarEventAvailabilityMask`](ekcalendareventavailabilitymask.md) — A bitmask indicating the event availability settings that the calendar can support.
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
