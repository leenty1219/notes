---
title: "availableInputsChangeNotification"
path: /documentation/avfaudio/avaudiosession/availableinputschangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/availableinputschangenotification
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# availableInputsChangeNotification

*Type Property*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class let availableInputsChangeNotification: NSNotification.Name
```

## Discussion

Notification sent to registered listeners when there are changes in [`availableInputs`](availableinputs.md).

There is no payload (userInfo dictionary) associated with the [`availableInputsChangeNotification`](availableinputschangenotification.md) notification.

## See Also

### Configuring inputs

- [`isInputAvailable`](isinputavailable.md) — A Boolean value that indicates whether an audio input path is available.
- [`availableInputs`](availableinputs.md) — An array of input ports available for audio routing.
- [`preferredInput`](preferredinput.md) — The preferred input port for audio routing.
- [`setPreferredInput(_:)`](setpreferredinput(__)~d174e0.md) — Sets the preferred input port for audio routing.
- [`inputDataSource`](inputdatasource.md) — The currently selected input data source.
- [`inputDataSources`](inputdatasources.md) — An array of available data sources for the audio session’s current input port.
- [`setInputDataSource(_:)`](setinputdatasource(__)~2ad368.md) — Selects a data source for the audio session’s current input port.
