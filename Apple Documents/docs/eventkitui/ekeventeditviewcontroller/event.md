---
title: "event"
path: /documentation/eventkitui/ekeventeditviewcontroller/event
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewcontroller/event
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# event

*Instance Property*

The event the user creates or edits using this view controller.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var event: EKEvent? { get set }
```

## Discussion

If `nil`, creates and adds a new event to the default calendar’s event store. To avoid throwing an exception, ensure that the event is in the specified event store.

## See Also

### Creating and Saving Events

- [`eventStore`](eventstore.md) — The event store used to save the event.
