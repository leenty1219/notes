---
title: "delegate"
path: /documentation/eventkitui/ekeventviewcontroller/delegate
url: https://developer.apple.com/documentation/eventkitui/ekeventviewcontroller/delegate
kind: property
module: EventKit UI
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# delegate

*Instance Property*

The event view controller’s delegate.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
weak var delegate: (any EKEventViewDelegate)? { get set }
```

## See Also

### Dismissing the Event Interface

- [`EKEventViewDelegate`](../ekeventviewdelegate.md) — Delegates used to display details for calendar events.
