---
title: "inputPickerInteractionDidEndPresenting(_:)"
path: /documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractiondidendpresenting(_:)
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/delegate-swift.protocol/inputpickerinteractiondidendpresenting(_:)
kind: method
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# inputPickerInteractionDidEndPresenting(_:)

*Instance Method*

Tells the delegate that the input picker view has finished presenting devices

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
optional func inputPickerInteractionDidEndPresenting(_ inputPickerInteraction: AVInputPickerInteraction)
```

## Parameters

- `inputPickerInteraction`: The current AVInputPickerInteraction.

## Discussion

The `isPresented` property is set to `YES` at this point, indicating that the presentation is complete.

## See Also

### Responding to life cycle events

- [`inputPickerInteractionWillBeginPresenting(_:)`](inputpickerinteractionwillbeginpresenting(__)~ca6ff7.md) — Tells the delegate that the input picker view is about to present devices.
- [`inputPickerInteractionWillBeginDismissing(_:)`](inputpickerinteractionwillbegindismissing(__)~cfde87.md) — Tells the delegate that the input picker view is about to dismiss devices.
- [`inputPickerInteractionDidEndDismissing(_:)`](inputpickerinteractiondidenddismissing(__)~d4d400.md) — Tells the delegate that the input picker view has finished dismissing devices.
