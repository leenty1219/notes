---
title: "overrideOutputAudioPort(_:)"
path: /documentation/avfaudio/avaudiosession/overrideoutputaudioport(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/overrideoutputaudioport(_:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# overrideOutputAudioPort(_:)

*Instance Method*

Temporarily changes the current audio route.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func overrideOutputAudioPort(_ portOverride: AVAudioSession.PortOverride) throws
```

## Parameters

- `portOverride`: The override option for audio output. For a list of constants, see [`AVAudioSession.PortOverride`](portoverride.md).

## Discussion

If your app uses the [`playAndRecord`](category-swift.struct/playandrecord.md) category, calling this method with the [`AVAudioSession.PortOverride.speaker`](portoverride/speaker.md) option causes the system to route audio to the built-in speaker and microphone regardless of other settings. This change remains in effect only until the current route changes or you call this method again with the [`AVAudioSession.PortOverride.none`](portoverride/none.md) option.

If you’d prefer to permanently enable this behavior, you should instead set the category’s [`defaultToSpeaker`](categoryoptions-swift.struct/defaulttospeaker.md) option. Setting this option routes to the speaker rather than the receiver if no other accessory such as headphones are in use.

> **Note**
>
>  The preferred method for routing audio to the speaker instead of the receiver for speakerphone functionality is through the use of the [`Media Player`](../../mediaplayer.md) framework’s [`MPVolumeView`](../../mediaplayer/mpvolumeview.md) class.

## Topics

### Port overrides

- [`AVAudioSession.PortOverride`](portoverride.md) — Constants for use with the [`overrideOutputAudioPort(_:)`](overrideoutputaudioport(__)~b7e163.md) method.

## See Also

### Configuring outputs

- [`outputDataSources`](outputdatasources.md) — An array of available output data sources for the current audio route.
- [`outputDataSource`](outputdatasource.md) — The currently selected output data source.
- [`setOutputDataSource(_:)`](setoutputdatasource(__)~368ad9.md) — Sets the output data source for an audio session.
- [`AVAudioSessionDataSourceDescription`](../avaudiosessiondatasourcedescription.md) — An object that defines a data source for an audio input or output, giving information such as the source’s name, location, and orientation.
