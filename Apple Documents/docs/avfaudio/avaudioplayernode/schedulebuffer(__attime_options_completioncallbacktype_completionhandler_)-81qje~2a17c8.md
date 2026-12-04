---
title: "scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)"
path: /documentation/avfaudio/avaudioplayernode/schedulebuffer(_:attime:options:completioncallbacktype:completionhandler:)-81qje
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/schedulebuffer(_:attime:options:completioncallbacktype:completionhandler:)-81qje
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)

*Instance Method*

Schedules playing samples from a read-only audio buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func scheduleBuffer(_ buffer: AVReadOnlyAudioPCMBuffer, atTime when: AVAudioTime? = nil, options: AVAudioPlayerNodeBufferOptions = [], completionCallbackType callbackType: AVAudioPlayerNodeCompletionCallbackType = .dataConsumed, completionHandler: (@Sendable () -> Void)? = nil)
```

## Parameters

- `buffer`: The read-only buffer to play.
- `when`: The time at which to play the buffer. Nil means “follow previous command”.
- `options`: Options for looping, interrupting, etc.
- `callbackType`: Specifies when the completion handler is called.
- `completionHandler`: Called after the buffer has been consumed, rendered, or played back. May be nil.

## See Also

### Scheduling buffers

- [`scheduleBuffer(_:at:options:completionHandler:)`](schedulebuffer(__at_options_completionhandler_)~776528.md) — Schedules the playing samples from an audio buffer at the time and playback options you specify.
- [`scheduleBuffer(_:completionHandler:)`](schedulebuffer(__completionhandler_)~f0de75.md) — Schedules the playing samples from an audio buffer.
- [`scheduleBuffer(_:at:options:completionCallbackType:completionHandler:)`](schedulebuffer(__at_options_completioncallbacktype_completionhandler_)~6bfe0f.md) — Schedules the playing samples from an audio buffer with the playback options you specify.
- [`scheduleBuffer(_:completionCallbackType:completionHandler:)`](schedulebuffer(__completioncallbacktype_completionhandler_)~919b5b.md) — Schedules the playing samples from an audio buffer with the callback option you specify.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-3ewd3~16e2c8.md) — Schedules playing samples from an audio buffer.
- [`AVAudioPlayerNodeBufferOptions`](../avaudioplayernodebufferoptions.md) — The buffer options that control the playback scheduling.
