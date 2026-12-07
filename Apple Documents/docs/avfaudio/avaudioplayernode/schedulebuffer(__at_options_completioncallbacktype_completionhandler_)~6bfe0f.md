---
title: "scheduleBuffer(_:at:options:completionCallbackType:completionHandler:)"
path: /documentation/avfaudio/avaudioplayernode/schedulebuffer(_:at:options:completioncallbacktype:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/schedulebuffer(_:at:options:completioncallbacktype:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# scheduleBuffer(_:at:options:completionCallbackType:completionHandler:)

*Instance Method*

Schedules the playing samples from an audio buffer with the playback options you specify.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func scheduleBuffer(_ buffer: AVAudioPCMBuffer, at when: AVAudioTime?, options: AVAudioPlayerNodeBufferOptions = [], completionCallbackType callbackType: AVAudioPlayerNodeCompletionCallbackType, completionHandler: (@Sendable (AVAudioPlayerNodeCompletionCallbackType) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func scheduleBuffer(_ buffer: AVAudioPCMBuffer, at when: AVAudioTime?, options: AVAudioPlayerNodeBufferOptions = [], completionCallbackType callbackType: AVAudioPlayerNodeCompletionCallbackType) async -> AVAudioPlayerNodeCompletionCallbackType
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `buffer`: The buffer to play.
- `when`: The time the buffer plays.
- `options`: The playback options that control buffer scheduling.
- `callbackType`: The option to specify when the system must call the completion handler.
- `completionHandler`: The handler the system calls after the player schedules the buffer for playback on the render thread, or the player stops.

## Discussion

## See Also

### Scheduling buffers

- [`scheduleBuffer(_:at:options:completionHandler:)`](schedulebuffer(__at_options_completionhandler_)~776528.md) — Schedules the playing samples from an audio buffer at the time and playback options you specify.
- [`scheduleBuffer(_:completionHandler:)`](schedulebuffer(__completionhandler_)~f0de75.md) — Schedules the playing samples from an audio buffer.
- [`scheduleBuffer(_:completionCallbackType:completionHandler:)`](schedulebuffer(__completioncallbacktype_completionhandler_)~919b5b.md) — Schedules the playing samples from an audio buffer with the callback option you specify.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-3ewd3~16e2c8.md) — Schedules playing samples from an audio buffer.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-81qje~2a17c8.md) — Schedules playing samples from a read-only audio buffer.
- [`AVAudioPlayerNodeBufferOptions`](../avaudioplayernodebufferoptions.md) — The buffer options that control the playback scheduling.
