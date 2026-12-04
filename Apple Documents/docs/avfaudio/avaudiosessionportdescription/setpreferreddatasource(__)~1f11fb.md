---
title: "setPreferredDataSource(_:)"
path: /documentation/avfaudio/avaudiosessionportdescription/setpreferreddatasource(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/setpreferreddatasource(_:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# setPreferredDataSource(_:)

*Instance Method*

Sets the preferred audio data source for the port.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
func setPreferredDataSource(_ dataSource: AVAudioSessionDataSourceDescription?) throws
```

## Parameters

- `dataSource`: The data source to use.

## Discussion

Call this method to request a change to the audio session’s preferred data source. To determine whether the change has taken effect, inspect the [`selectedDataSource`](selecteddatasource.md) property. (For details, see Configuring standard audio behaviors in the [`AVAudioSession`](../avaudiosession.md) class reference).

If the port is in use, changing this setting is likely to result in a route reconfiguration.

Set a preferred data source only after setting the audio session’s category and mode, and activating the session.

## See Also

### Managing a port’s data sources

- [`dataSources`](datasources.md) — The available data sources for the port.
- [`selectedDataSource`](selecteddatasource.md) — The currently selected audio data source for the port.
- [`preferredDataSource`](preferreddatasource.md) — The preferred audio data source for the port.
