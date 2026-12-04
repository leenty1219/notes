---
title: "inputPickerInteractionDidEndDismissing(_:)"
path: /documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractiondidenddismissing(_:)
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractiondidenddismissing(_:)
kind: method
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# inputPickerInteractionDidEndDismissing(_:)

*Instance Method*

Tells the delegate that the input picker view has finished dismissing devices.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
optional func inputPickerInteractionDidEndDismissing(_ inputPickerInteraction: AVInputPickerInteraction)
```

## Parameters

- `inputPickerInteraction`: The current AVInputPickerInteraction.

## Discussion

The `isPresented` property is set to `NO` at this point, indicating that the dismissal is complete.

## See Also

### Responding to life cycle events

- [`inputPickerInteractionWillBeginPresenting(_:)`](inputpickerinteractionwillbeginpresenting(__)~ca6ff7.md) — Tells the delegate that the input picker view is about to present devices.
- [`inputPickerInteractionDidEndPresenting(_:)`](inputpickerinteractiondidendpresenting(__)~1751a4.md) — Tells the delegate that the input picker view has finished presenting devices
- [`inputPickerInteractionWillBeginDismissing(_:)`](inputpickerinteractionwillbegindismissing(__)~cfde87.md) — Tells the delegate that the input picker view is about to dismiss devices.
