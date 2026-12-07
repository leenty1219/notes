---
title: "preferredDataSource"
path: /documentation/avfaudio/avaudiosessionportdescription/preferreddatasource
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/preferreddatasource
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredDataSource

*Instance Property*

The preferred audio data source for the port.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredDataSource: AVAudioSessionDataSourceDescription? { get }
```

## Discussion

The value of this property indicates the data source selected using the [`setPreferredDataSource(_:)`](setpreferreddatasource(__)~1f11fb.md) method. To see the actual data source, use the [`selectedDataSource`](selecteddatasource.md) property.

If `nil`, the port doesn’t support selecting between multiple data sources, or no preferred data source has been selected.

## See Also

### Managing a port’s data sources

- [`dataSources`](datasources.md) — The available data sources for the port.
- [`selectedDataSource`](selecteddatasource.md) — The currently selected audio data source for the port.
- [`setPreferredDataSource(_:)`](setpreferreddatasource(__)~1f11fb.md) — Sets the preferred audio data source for the port.
