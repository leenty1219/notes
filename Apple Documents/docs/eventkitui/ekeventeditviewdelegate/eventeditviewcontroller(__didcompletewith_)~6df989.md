---
title: "eventEditViewController(_:didCompleteWith:)"
path: /documentation/eventkitui/ekeventeditviewdelegate/eventeditviewcontroller(_:didcompletewith:)
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewdelegate/eventeditviewcontroller(_:didcompletewith:)
kind: method
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# eventEditViewController(_:didCompleteWith:)

*Instance Method*

Invoked when the user finishes editing an event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
func eventEditViewController(_ controller: EKEventEditViewController, didCompleteWith action: EKEventEditViewAction)
```

## Parameters

- `controller`: The edit view controller presenting the event.
- `action`: The action the user took to end editing.

## Discussion

Implement this method to dismiss the modal event edit view controller.

## See Also

### Finishing an Edit

- [`EKEventEditViewAction`](../ekeventeditviewaction.md) — The action taken by the user after editing an event.
