---
title: "inputPickerInteractionWillBeginPresenting(_:)"
path: /documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractionwillbeginpresenting(_:)
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractionwillbeginpresenting(_:)
kind: method
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# inputPickerInteractionWillBeginPresenting(_:)

*Instance Method*

Tells the delegate that the input picker view is about to present devices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
optional func inputPickerInteractionWillBeginPresenting(_ inputPickerInteraction: AVInputPickerInteraction)
```

## Parameters

- `inputPickerInteraction`: The current AVInputPickerInteraction.

## See Also

### Responding to life cycle events

- [`inputPickerInteractionDidEndPresenting(_:)`](inputpickerinteractiondidendpresenting(__)~1751a4.md) — Tells the delegate that the input picker view has finished presenting devices
- [`inputPickerInteractionWillBeginDismissing(_:)`](inputpickerinteractionwillbegindismissing(__)~cfde87.md) — Tells the delegate that the input picker view is about to dismiss devices.
- [`inputPickerInteractionDidEndDismissing(_:)`](inputpickerinteractiondidenddismissing(__)~d4d400.md) — Tells the delegate that the input picker view has finished dismissing devices.
