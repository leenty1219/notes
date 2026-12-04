---
title: "setActive:error:"
path: /documentation/avfaudio/avaudiosession/setactive:error:
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setactive:error:
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setActive:error:

*Instance Method*

Activates or deactivates your app’s audio session.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (BOOL) setActive:(BOOL) active error:(NSError **) outError;
```

## Parameters

- `active`: Use [`true`](../../swift/true.md) to activate your app’s audio session, or [`false`](../../swift/false.md) to deactivate it.
- `outError`: On input, a pointer to an error object. If an error occurs, the framework sets the pointer to an [`NSError`](../../foundation/nserror.md) object that describes the error. If you don’t want error information, pass in `nil`.

## Return Value

[`true`](../../swift/true.md) if the system successfully changed the active state; otherwise [`false`](../../swift/false.md).

## Discussion

Your app may activate a session with category [`playback`](category-swift.struct/playback.md) when another app is hosting a call, for example to start a `SharePlay` activity. However, your app isn’t permitted to capture the microphone of the active call.

> **Note**
>
>  If you attempt to activate a session with category [`record`](category-swift.struct/record.md) or [`playAndRecord`](category-swift.struct/playandrecord.md) when another app is already hosting a call, then your session fails with the error [`AVAudioSessionErrorInsufficientPriority`](../../coreaudiotypes/avaudiosessionerrorinsufficientpriority.md).

The session fails to activate if another audio session has higher priority than yours (such as a phone call) and neither audio session allows mixing. Deactivating an audio session with running audio objects stops the objects, makes the session inactive, and returns an [`AVAudioSession.ErrorCode.isBusy`](../../coreaudiotypes/avaudiosession/errorcode/isbusy.md) error.

When your app deactivates a session, the return value is [`false`](../../foundation/nsexpression/false.md) but the active state changes to deactivate.

## See Also

### Activating and deactivating the session

- [`setActive(_:options:)`](setactive(__options_)~858ed2.md) — Activates or deactivates your app’s audio session using the specified options.
- [`activate(options:completionHandler:)`](activate(options_completionhandler_)~d95af2.md) — Activates an audio session asynchronously.
- [`deactivate(options:completionHandler:)`](deactivate(options_completionhandler_)~8d1d3a.md) — Deactivates the audio session asynchronously.
- [`AVAudioSessionActivationOptions`](../avaudiosessionactivationoptions.md) — Constants that describe the options to pass when activating the audio session.
- [`AVAudioSessionDeactivationOptions`](../avaudiosessiondeactivationoptions.md) — Options for deactivating an AVAudioSession
