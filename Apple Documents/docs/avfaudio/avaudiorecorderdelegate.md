---
title: "AVAudioRecorderDelegate"
path: /documentation/avfaudio/avaudiorecorderdelegate
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate
kind: protocol
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioRecorderDelegate

*Protocol*

A protocol that defines the methods to respond to audio recording events and encoding errors.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
protocol AVAudioRecorderDelegate : NSObjectProtocol, Sendable
```

## Topics

### Responding to recording completion

- [`audioRecorderDidFinishRecording(_:successfully:)`](avaudiorecorderdelegate/audiorecorderdidfinishrecording(__successfully_)~4719c5.md) — Tells the delegate when recording stops or finishes due to reaching its time limit.

### Responding to audio encoding errors

- [`audioRecorderEncodeErrorDidOccur(_:error:)`](avaudiorecorderdelegate/audiorecorderencodeerrordidoccur(__error_)~2ce4dd.md) — Tells the delegate that the audio recorder encountered an encoding error during recording.

### Responding to audio interruptions

- [`audioRecorderBeginInterruption(_:)`](avaudiorecorderdelegate/audiorecorderbegininterruption(__)~a5c3b1.md) — Tells the delegate that the system interrupted the audio recording. *(deprecated)*
- [`audioRecorderEndInterruption(_:)`](avaudiorecorderdelegate/audiorecorderendinterruption(__)~8e12c0.md) — Tells the delegate that the audio session interruption ended. *(deprecated)*
- [`audioRecorderEndInterruption(_:withOptions:)`](avaudiorecorderdelegate/audiorecorderendinterruption(__withoptions_)~f6213d.md) — Tells the delegate that the audio session interruption ended with options. *(deprecated)*
- [`audioRecorderEndInterruption(_:withFlags:)`](avaudiorecorderdelegate/audiorecorderendinterruption(__withflags_)~9c6016.md) — Tells the delegate that the audio session interruption ended with flags. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding to recorder events

- [`delegate`](avaudiorecorder/delegate.md) — The delegate object for the audio recorder.
