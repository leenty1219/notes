---
title: "audioRecorderDidFinishRecording(_:successfully:)"
path: /documentation/avfaudio/avaudiorecorderdelegate/audiorecorderdidfinishrecording(_:successfully:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorderdelegate/audiorecorderdidfinishrecording(_:successfully:)
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# audioRecorderDidFinishRecording(_:successfully:)

*Instance Method*

Tells the delegate when recording stops or finishes due to reaching its time limit.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
optional func audioRecorderDidFinishRecording(_ recorder: AVAudioRecorder, successfully flag: Bool)
```

## Parameters

- `recorder`: The audio recorder that finished recording.
- `flag`: A Boolean value that indicates whether the recording stopped successfully.

## Discussion

The system doesn’t call this method if the recorder stops due to an interruption.
