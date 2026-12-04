---
title: "inputDataSource"
path: /documentation/avfaudio/avaudiosession/inputdatasource
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/inputdatasource
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# inputDataSource

*Instance Property*

The currently selected input data source.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var inputDataSource: AVAudioSessionDataSourceDescription? { get }
```

## Discussion

The value of this property is [`nil`](../../objectivec/nil-227m0.md) if switching between multiple input sources isn’t currently possible. Only certain devices and peripherals, such as an iPhone equipped with both front- and rear-facing microphones, support this feature.

## See Also

### Configuring inputs

- [`isInputAvailable`](isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`availableInputs`](availableinputs.md) — An array of input ports available for audio routing.
- [`preferredInput`](preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
- [`availableInputsChangeNotification`](availableinputschangenotification.md)
