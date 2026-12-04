---
title: "setActive(_:options:)"
path: /documentation/avfaudio/avaudiosession/setactive(_:options:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setactive(_:options:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setActive(_:options:)

*Instance Method*

Activates or deactivates your app’s audio session using the specified options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setActive(_ active: Bool, options: AVAudioSession.SetActiveOptions = []) throws
```

## Parameters

- `active`: Specify [`true`](../../swift/true.md) to activate your app’s audio session, or [`false`](../../swift/false.md) to deactivate it.
- `options`: An integer bit mask containing one or more constants from the [`AVAudioSession.SetActiveOptions`](setactiveoptions.md) enumeration.

## Discussion

Your app may activate a session with category [`playback`](category-swift.struct/playback.md) when another app is hosting a call, for example to start a `SharePlay` activity. However, your app isn’t permitted to capture the microphone of the active call.

> **Note**
>
>  If you attempt to activate a session with category [`record`](category-swift.struct/record.md) or [`playAndRecord`](category-swift.struct/playandrecord.md) when another app is already hosting a call, then your session fails with the error [`AVAudioSessionErrorInsufficientPriority`](../../coreaudiotypes/avaudiosessionerrorinsufficientpriority.md).

The session fails to activate if another audio session has higher priority than yours (such as a phone call) and neither audio session allows mixing. Deactivating an audio session with running audio objects stops the objects, makes the session inactive, and returns an [`AVAudioSession.ErrorCode.isBusy`](../../coreaudiotypes/avaudiosession/errorcode/isbusy.md) error.

When your app deactivates a session, the return value is [`false`](../../foundation/nsexpression/false.md) but the active state changes to deactivate.

## Topics

### Activation options

- [`AVAudioSession.SetActiveOptions`](setactiveoptions.md) — Options that provide additional information about your app’s audio intentions upon session deactivation.

## See Also

### Activating and deactivating the session

- [`activate(options:completionHandler:)`](activate(options_completionhandler_)~d95af2.md) — Activates an audio session asynchronously.
- [`deactivate(options:completionHandler:)`](deactivate(options_completionhandler_)~8d1d3a.md) — Deactivates the audio session asynchronously.
- [`AVAudioSessionActivationOptions`](../avaudiosessionactivationoptions.md) — Constants that describe the options to pass when activating the audio session.
- [`AVAudioSessionDeactivationOptions`](../avaudiosessiondeactivationoptions.md) — Options for deactivating an AVAudioSession
