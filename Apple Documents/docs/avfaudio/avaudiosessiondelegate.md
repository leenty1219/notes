---
title: "AVAudioSessionDelegate"
path: /documentation/avfaudio/avaudiosessiondelegate
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondelegate
kind: protocol
module: AVFAudio
platforms: "Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)"
---

# AVAudioSessionDelegate

*Protocol*

A protocol that defines responses to changes in state for the audio session.

**Availability:** Mac Catalyst 14.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0)

```swift
protocol AVAudioSessionDelegate : NSObjectProtocol
```

## Overview

The delegate of an `AVAudioSession` object must adopt the `AVAudioSessionDelegate` protocol. The methods in this protocol are optional. They allow a delegate to respond to the following sorts of changes in state:

- Changes to the availability of audio input
- Audio session interruption, or end of audio session interruption

An `AVAudioSession` delegate can respond to interruptions at the audio session level. You can use this interface along with any iOS audio technology. For example, your `AVAudioSession` delegate can handle interruptions for OpenAL and audio unit playback.

When using the AVFoundation framework for recording or playback, you can also respond to interruptions at the individual recorder or player level. To do this, create audio recorder or audio player delegates using the protocols described in [`AVAudioRecorderDelegate`](avaudiorecorderdelegate.md) and [`AVAudioPlayerDelegate`](avaudioplayerdelegate.md).

## Topics

### Responding to session events

- [`beginInterruption()`](avaudiosessiondelegate/begininterruption().md) — Called after your audio session is interrupted. *(deprecated)*
- [`endInterruption()`](avaudiosessiondelegate/endinterruption().md) — Called after your audio session interruption ends. *(deprecated)*
- [`endInterruption(withFlags:)`](avaudiosessiondelegate/endinterruption(withflags_)~2269b4.md) — Called after your audio session interruption ends, with flags indicating the state of the audio session. *(deprecated)*
- [`inputIsAvailableChanged(_:)`](avaudiosessiondelegate/inputisavailablechanged(__)~c87cb7.md) — Called after the availability of audio input changes on a device. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Responding to audio session changes

- [`delegate`](avaudiosession/delegate.md) — The delegate object for the audio session. *(deprecated)*
