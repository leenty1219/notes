---
title: "isInputAvailable"
path: /documentation/avfaudio/avaudiosession/isinputavailable
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isinputavailable
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isInputAvailable

*Instance Property*

A Boolean value that indicates whether an audio input path is available.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isInputAvailable: Bool { get }
```

## Return Value

[`true`](../../swift/true.md) if an input route is available, otherwise [`false`](../../swift/false.md).

## Discussion

Use this property to determine whether the device currently supports audio input.

This property is key-value observable.

## See Also

### Configuring inputs

- [`availableInputs`](availableinputs.md) — An array of input ports available for audio routing.
- [`preferredInput`](preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
- [`availableInputsChangeNotification`](availableinputschangenotification.md)
