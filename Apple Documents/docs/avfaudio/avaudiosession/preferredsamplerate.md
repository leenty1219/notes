---
title: "preferredSampleRate"
path: /documentation/avfaudio/avaudiosession/preferredsamplerate
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredsamplerate
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredSampleRate

*Instance Property*

The preferred sample rate, in hertz.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredSampleRate: Double { get }
```

## Discussion

The value of this property indicates the preferred sample rate set using the [`setPreferredSampleRate(_:)`](setpreferredsamplerate(__)~9cee75.md) method.

To determine the actual sample rate, query the [`sampleRate`](samplerate.md) property.

## See Also

### Configuring sample rate

- [`sampleRate`](samplerate.md) — The current audio sample rate, in hertz.
- [`setPreferredSampleRate(_:)`](setpreferredsamplerate(__)~9cee75.md) — Sets the preferred sample rate for audio input and output.
