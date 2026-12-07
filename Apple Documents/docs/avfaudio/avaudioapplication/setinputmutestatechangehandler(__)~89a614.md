---
title: "setInputMuteStateChangeHandler(_:)"
path: /documentation/avfaudio/avaudioapplication/setinputmutestatechangehandler(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/setinputmutestatechangehandler(_:)
kind: method
module: AVFAudio
platforms: "macOS 14.0+"
---

# setInputMuteStateChangeHandler(_:)

*Instance Method*

Sets a callback to handle changes to application-level audio muting states.

**Availability:** macOS 14.0+

```swift
func setInputMuteStateChangeHandler(_ inputMuteHandler: ((Bool) -> Bool)?) throws
```

## Parameters

- `inputMuteHandler`: A callback that the system invokes when the input mute state changes. If the callback receives a [`true`](../../swift/true.md) value, mute all input audio samples until the next time the system calls the handler. Return a value of [`true`](../../swift/true.md) if you muted input successfully, or in exceptional cases, return [`false`](../../swift/false.md) to indicate the mute action fails.

## Discussion

Use this method to set a closure to handle your macOS app’s input muting logic. The system calls thie closure when the input mute state changes, either due to setting the [`isInputMuted`](isinputmuted.md) state, or due to a Bluetooth audio accessory gesture (certain AirPods / Beats headphones) changing the mute state.

Since the input mute handling logic should happen a single place, subsequent calls to this method overwrite any previously registered block with the one you provide. You can specify a `nil` to cancel the callback.

> **Note**
>
>  This method is available in macOS only. On other platforms, the system handles muting logic internally. Perform your input muting logic within this closure, and perform your user interface updates within the handler for [`inputMuteStateChangeNotification`](inputmutestatechangenotification.md).

## See Also

### Managing audio input mute state

- [`isInputMuted`](isinputmuted.md) — A Boolean value that indicates whether the app’s audio input is in a muted state.
- [`setInputMuted(_:)`](setinputmuted(__)~8d5222.md) — Sets a Boolean value that indicates whether the app’s audio input is in a muted state.
- [`inputMuteStateChangeNotification`](inputmutestatechangenotification.md) — A notification the system posts when the app’s audio input mute state changes.
