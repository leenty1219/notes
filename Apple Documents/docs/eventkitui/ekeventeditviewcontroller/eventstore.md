---
title: "eventStore"
path: /documentation/eventkitui/ekeventeditviewcontroller/eventstore
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewcontroller/eventstore
kind: property
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# eventStore

*Instance Property*

The event store used to save the event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var eventStore: EKEventStore! { get set }
```

## Discussion

This property must be set before displaying the view.

## See Also

### Creating and Saving Events

- [`event`](event.md) — The event the user creates or edits using this view controller.
