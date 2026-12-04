---
title: "AVInputPickerInteraction.Delegate"
path: /documentation/avkit/avinputpickerinteraction/delegate-swift.protocol
url: https://developer.apple.com/documentation/avkit/avinputpickerinteraction/delegate-swift.protocol
kind: protocol
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVInputPickerInteraction.Delegate

*Protocol*

The `AVInputPickerInteractionDelegate` protocol defines methods you use to receive notifications about transitions in an `AVInputPickerInteraction` object.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
protocol Delegate : NSObjectProtocol
```

## Topics

### Responding to life cycle events

- [`inputPickerInteractionWillBeginPresenting(_:)`](delegate-swift.protocol/inputpickerinteractionwillbeginpresenting(__)~ca6ff7.md) — Tells the delegate that the input picker view is about to present devices.
- [`inputPickerInteractionDidEndPresenting(_:)`](delegate-swift.protocol/inputpickerinteractiondidendpresenting(__)~1751a4.md) — Tells the delegate that the input picker view has finished presenting devices
- [`inputPickerInteractionWillBeginDismissing(_:)`](delegate-swift.protocol/inputpickerinteractionwillbegindismissing(__)~cfde87.md) — Tells the delegate that the input picker view is about to dismiss devices.
- [`inputPickerInteractionDidEndDismissing(_:)`](delegate-swift.protocol/inputpickerinteractiondidenddismissing(__)~d4d400.md) — Tells the delegate that the input picker view has finished dismissing devices.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Setting the delegate

- [`delegate`](delegate-swift.property.md) — The input picker view’s delegate.
