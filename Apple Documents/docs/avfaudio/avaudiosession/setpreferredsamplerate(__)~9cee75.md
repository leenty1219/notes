---
title: "setPreferredSampleRate(_:)"
path: /documentation/avfaudio/avaudiosession/setpreferredsamplerate(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setpreferredsamplerate(_:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# setPreferredSampleRate(_:)

*Instance Method*

Sets the preferred sample rate for audio input and output.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
func setPreferredSampleRate(_ sampleRate: Double) throws
```

## Parameters

- `sampleRate`: The hardware sample rate to use. The available range is device dependent and is typically from 8000 through 48000 hertz.

## Discussion

This method requests a change to the input and output audio sample rate. To see the effect of this change, use the [`sampleRate`](samplerate.md) property.

You can set a preferred sample rate before or after activating the audio session.

## See Also

### Configuring sample rate

- [`sampleRate`](samplerate.md) — The current audio sample rate, in hertz.
- [`preferredSampleRate`](preferredsamplerate.md) — The preferred sample rate, in hertz.
