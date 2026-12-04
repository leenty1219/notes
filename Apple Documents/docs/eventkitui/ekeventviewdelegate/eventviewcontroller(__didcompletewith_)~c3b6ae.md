---
title: "eventViewController(_:didCompleteWith:)"
path: /documentation/eventkitui/ekeventviewdelegate/eventviewcontroller(_:didcompletewith:)
url: https://developer.apple.com/documentation/eventkitui/ekeventviewdelegate/eventviewcontroller(_:didcompletewith:)
kind: method
module: EventKit UI
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# eventViewController(_:didCompleteWith:)

*Instance Method*

Invoked when closing the event view controller.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
func eventViewController(_ controller: EKEventViewController, didCompleteWith action: EKEventViewAction)
```

## Parameters

- `controller`: The event view controller to close.
- `action`: The action taken to prompt closing the event view controller. See [`EKEventViewAction`](../ekeventviewaction.md) for a list of possible values.

## See Also

### Responding to the Interface’s Dismissal

- [`EKEventViewAction`](../ekeventviewaction.md) — Describes the action taken to close the event view controller.
