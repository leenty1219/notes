---
title: "preferredInput"
path: /documentation/avfaudio/avaudiosession/preferredinput
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/preferredinput
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredInput

*Instance Property*

The preferred input port for audio routing.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredInput: AVAudioSessionPortDescription? { get }
```

## Discussion

The value of this property indicates the input port selected using the [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) method. To see the actual current input port, use the [`currentRoute`](currentroute.md) property. This property returns [`nil`](../../objectivec/nil-227m0.md) if you haven’t set a preference or if the previously set preferred input is no longer available.

## See Also

### Configuring inputs

- [`isInputAvailable`](isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`availableInputs`](availableinputs.md) — An array of input ports available for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
- [`availableInputsChangeNotification`](availableinputschangenotification.md)
