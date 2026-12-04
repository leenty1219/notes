---
title: "eventEditViewControllerDefaultCalendar(forNewEvents:)"
path: /documentation/eventkitui/ekeventeditviewdelegate/eventeditviewcontrollerdefaultcalendar(fornewevents:)
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewdelegate/eventeditviewcontrollerdefaultcalendar(fornewevents:)
kind: method
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# eventEditViewControllerDefaultCalendar(forNewEvents:)

*Instance Method*

The default calendar to use when creating new events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func eventEditViewControllerDefaultCalendar(forNewEvents controller: EKEventEditViewController) -> EKCalendar
```

## Parameters

- `controller`: The event edit view controller requesting the default calendar.

## Discussion

If the delegate does not implement this method, uses the event store’s [`defaultCalendarForNewEvents`](../../eventkit/ekeventstore/defaultcalendarfornewevents.md) property instead.
