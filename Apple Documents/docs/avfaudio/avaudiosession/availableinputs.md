---
title: "availableInputs"
path: /documentation/avfaudio/avaudiosession/availableinputs
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/availableinputs
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# availableInputs

*Instance Property*

An array of input ports available for audio routing.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var availableInputs: [AVAudioSessionPortDescription]? { get }
```

## Discussion

The active audio session category and mode determine the number of inputs this property returns. For example, if the session’s category is [`playAndRecord`](category-swift.struct/playandrecord.md), the array may contain a built-in microphone port and, if connected, a headset microphone port. Alternatively, if the session’s category is [`playback`](category-swift.struct/playback.md), this property returns an empty array.

## See Also

### Configuring inputs

- [`isInputAvailable`](isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`preferredInput`](preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
- [`availableInputsChangeNotification`](availableinputschangenotification.md)
