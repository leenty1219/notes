---
title: "inputPickerInteractionWillBeginDismissing(_:)"
path: /documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractionwillbegindismissing(_:)
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractionwillbegindismissing(_:)
kind: method
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# inputPickerInteractionWillBeginDismissing(_:)

*Instance Method*

Tells the delegate that the input picker view is about to dismiss devices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
optional func inputPickerInteractionWillBeginDismissing(_ inputPickerInteraction: AVInputPickerInteraction)
```

## Parameters

- `inputPickerInteraction`: The current AVInputPickerInteraction.

## See Also

### Responding to life cycle events

- [`inputPickerInteractionWillBeginPresenting(_:)`](inputpickerinteractionwillbeginpresenting(__)~ca6ff7.md) — Tells the delegate that the input picker view is about to present devices.
- [`inputPickerInteractionDidEndPresenting(_:)`](inputpickerinteractiondidendpresenting(__)~1751a4.md) — Tells the delegate that the input picker view has finished presenting devices
- [`inputPickerInteractionDidEndDismissing(_:)`](inputpickerinteractiondidenddismissing(__)~d4d400.md) — Tells the delegate that the input picker view has finished dismissing devices.
