---
title: "setOutputDataSource(_:)"
path: /documentation/avfaudio/avaudiosession/setoutputdatasource(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setoutputdatasource(_:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# setOutputDataSource(_:)

*Instance Method*

Sets the output data source for an audio session.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
func setOutputDataSource(_ dataSource: AVAudioSessionDataSourceDescription?) throws
```

## Parameters

- `dataSource`: The data source for the audio session’s output.

## Discussion

You can change the output source to one of the [`AVAudioSessionDataSourceDescription`](../avaudiosessiondatasourcedescription.md) objects in the [`outputDataSources`](outputdatasources.md) array. Only certain USB accessories support this feature.

## See Also

### Configuring outputs

- [`outputDataSources`](outputdatasources.md) — An array of available output data sources for the current audio route.
- [`outputDataSource`](outputdatasource.md) — The currently selected output data source.
- [`AVAudioSessionDataSourceDescription`](../avaudiosessiondatasourcedescription.md) — An object that defines a data source for an audio input or output, giving information such as the source’s name, location, and orientation.
- [`overrideOutputAudioPort(_:)`](overrideoutputaudioport(__)~b7e163.md) — Temporarily changes the current audio route.
