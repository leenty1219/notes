---
title: "deactivate(options:completionHandler:)"
path: /documentation/avfaudio/avaudiosession/deactivate(options:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/deactivate(options:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# deactivate(options:completionHandler:)

*Instance Method*

Deactivates the audio session asynchronously.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func deactivate(options: AVAudioSessionDeactivationOptions = [], completionHandler handler: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
func deactivate(options: AVAudioSessionDeactivationOptions = []) async throws -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `options`: Deactivation options.
- `handler`: A completion handler called with a success flag and an error if deactivation failed.

## Discussion

This method returns immediately without blocking the calling thread. The system calls the completion handler with the result.

## See Also

### Activating and deactivating the session

- [`setActive(_:options:)`](setactive(__options_)~858ed2.md) — Activates or deactivates your app’s audio session using the specified options.
- [`activate(options:completionHandler:)`](activate(options_completionhandler_)~d95af2.md) — Activates an audio session asynchronously.
- [`AVAudioSessionActivationOptions`](../avaudiosessionactivationoptions.md) — Constants that describe the options to pass when activating the audio session.
- [`AVAudioSessionDeactivationOptions`](../avaudiosessiondeactivationoptions.md) — Options for deactivating an AVAudioSession
