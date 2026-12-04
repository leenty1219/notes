---
title: "setInputMuted(_:)"
path: /documentation/avfaudio/avaudioapplication/setinputmuted(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication/setinputmuted(_:)
kind: method
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+"
---

# setInputMuted(_:)

*Instance Method*

Sets a Boolean value that indicates whether the app’s audio input is in a muted state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 26.0+, watchOS 10.0+

```swift
func setInputMuted(_ muted: Bool) throws
```

## Parameters

- `muted`: A Boolean value that indicates the new mute state.

## Discussion

In platforms that use [`AVAudioSession`](../avaudiosession.md), setting the value to [`true`](../../swift/true.md) mutes all sources of audio input in the app. In macOS, the system instead invokes the callback that you register by calling [`setInputMuteStateChangeHandler(_:)`](setinputmutestatechangehandler(__)~89a614.md) to handle input muting.

> **Note**
>
>  This setting is specific to your app and doesn’t affect hardware mute state.

## See Also

### Managing audio input mute state

- [`isInputMuted`](isinputmuted.md) — A Boolean value that indicates whether the app’s audio input is in a muted state.
- [`inputMuteStateChangeNotification`](inputmutestatechangenotification.md) — A notification the system posts when the app’s audio input mute state changes.
- [`setInputMuteStateChangeHandler(_:)`](setinputmutestatechangehandler(__)~89a614.md) — Sets a callback to handle changes to application-level audio muting states.
