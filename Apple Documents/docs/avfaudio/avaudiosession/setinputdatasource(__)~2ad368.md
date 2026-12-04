---
title: "setInputDataSource(_:)"
path: /documentation/avfaudio/avaudiosession/setinputdatasource(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setinputdatasource(_:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# setInputDataSource(_:)

*Instance Method*

Selects a data source for the audio session’s current input port.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
func setInputDataSource(_ dataSource: AVAudioSessionDataSourceDescription?) throws
```

## Parameters

- `dataSource`: The data source for the audio session’s input.

## Discussion

You can set the input source to exactly one of the [`AVAudioSessionDataSourceDescription`](../avaudiosessiondatasourcedescription.md) objects in the [`inputDataSources`](inputdatasources.md) array. Only certain devices and peripherals, such as an iPhone equipped with both front- and rear-facing microphones, support switching among input sources.

## See Also

### Configuring inputs

- [`isInputAvailable`](isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`availableInputs`](availableinputs.md) — An array of input ports available for audio routing.
- [`preferredInput`](preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`availableInputsChangeNotification`](availableinputschangenotification.md)
