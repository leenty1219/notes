---
title: "cgColor"
path: /documentation/eventkit/ekcalendar/cgcolor
url: https://developer.apple.com/documentation/eventkit/ekcalendar/cgcolor
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# cgColor

*Instance Property*

The calendar’s color.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var cgColor: CGColor! { get set }
```

## Discussion

This property is the equivalent of the [`color`](color.md) property in macOS.

## See Also

### Accessing Calendar Properties

- [`EKCalendarType`](../ekcalendartype.md) — Possible calendar types.
- [`EKCalendarEventAvailabilityMask`](../ekcalendareventavailabilitymask.md) — A bitmask indicating the event availability settings that the calendar can support.
- [`allowsContentModifications`](allowscontentmodifications.md) — A Boolean value that indicates whether you can add, edit, and delete items in the calendar.
- [`color`](color.md) — The calendar’s color.
- [`isImmutable`](isimmutable.md) — A Boolean value indicating whether the calendar’s properties can be edited or deleted.
- [`title`](title.md) — The calendar’s title.
- [`type`](type.md) — The calendar’s type.
- [`allowedEntityTypes`](allowedentitytypes.md) — The entity types this calendar can contain.
- [`source`](source.md) — The source object representing the account to which this calendar belongs.
- [`isSubscribed`](issubscribed.md) — A Boolean value indicating whether the calendar is a subscribed calendar.
- [`supportedEventAvailabilities`](supportedeventavailabilities.md) — The event availability settings supported by this calendar, as indicated by a bitmask.
- [`calendarIdentifier`](calendaridentifier.md) — A unique identifier for the calendar.
- [`DATETIME_COMPONENTS_DO_NOT_USE()`](../datetime_components_do_not_use().md) — A deprecated function. *(deprecated)*
- [`DATE_COMPONENTS_DO_NOT_USE()`](../date_components_do_not_use().md) — A deprecated function. *(deprecated)*
