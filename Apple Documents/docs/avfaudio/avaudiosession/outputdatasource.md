---
title: "outputDataSource"
path: /documentation/avfaudio/avaudiosession/outputdatasource
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/outputdatasource
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputDataSource

*Instance Property*

The currently selected output data source.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var outputDataSource: AVAudioSessionDataSourceDescription? { get }
```

## Discussion

The value of this property is [`nil`](../../objectivec/nil-227m0.md) if switching between multiple output sources isn’t currently possible. Only certain USB accessories support switching output sources.

## See Also

### Configuring outputs

- [`outputDataSources`](outputdatasources.md) — An array of available output data sources for the current audio route.
- [`setOutputDataSource(_:)`](setoutputdatasource(__)~368ad9.md) — Sets the output data source for an audio session.
- [`AVAudioSessionDataSourceDescription`](../avaudiosessiondatasourcedescription.md) — An object that defines a data source for an audio input or output, giving information such as the source’s name, location, and orientation.
- [`overrideOutputAudioPort(_:)`](overrideoutputaudioport(__)~b7e163.md) — Temporarily changes the current audio route.
