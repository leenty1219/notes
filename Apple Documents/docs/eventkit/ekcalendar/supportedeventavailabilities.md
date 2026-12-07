---
title: "supportedEventAvailabilities"
path: /documentation/eventkit/ekcalendar/supportedeventavailabilities
url: https://developer.apple.com/documentation/eventkit/ekcalendar/supportedeventavailabilities
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# supportedEventAvailabilities

*Instance Property*

The event availability settings supported by this calendar, as indicated by a bitmask.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var supportedEventAvailabilities: EKCalendarEventAvailabilityMask { get }
```

## Discussion

If the calendar doesn’t support event availability settings, this value is [`EKCalendarEventAvailabilityNone`](../ekcalendareventavailabilitymask/ekcalendareventavailabilitynone.md).

## See Also

### Accessing Calendar Properties

- [`EKCalendarType`](../ekcalendartype.md) — Possible calendar types.
- [`EKCalendarEventAvailabilityMask`](../ekcalendareventavailabilitymask.md) — A bitmask indicating the event availability settings that the calendar can support.
- [`allowsContentModifications`](allowscontentmodifications.md) — A Boolean value that indicates whether you can add, edit, and delete items in the calendar.
- [`cgColor`](cgcolor.md) — The calendar’s color.
- [`color`](color.md) — The calendar’s color.
- [`isImmutable`](isimmutable.md) — A Boolean value indicating whether the calendar’s properties can be edited or deleted.
- [`title`](title.md) — The calendar’s title.
- [`type`](type.md) — The calendar’s type.
- [`allowedEntityTypes`](allowedentitytypes.md) — The entity types this calendar can contain.
- [`source`](source.md) — The source object representing the account to which this calendar belongs.
- [`isSubscribed`](issubscribed.md) — A Boolean value indicating whether the calendar is a subscribed calendar.
- [`calendarIdentifier`](calendaridentifier.md) — A unique identifier for the calendar.
- [`DATETIME_COMPONENTS_DO_NOT_USE()`](../datetime_components_do_not_use().md) — A deprecated function. *(deprecated)*
- [`DATE_COMPONENTS_DO_NOT_USE()`](../date_components_do_not_use().md) — A deprecated function. *(deprecated)*
