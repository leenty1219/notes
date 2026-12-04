---
title: "selectedDataSource"
path: /documentation/avfaudio/avaudiosessionportdescription/selecteddatasource
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/selecteddatasource
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# selectedDataSource

*Instance Property*

The currently selected audio data source for the port.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var selectedDataSource: AVAudioSessionDataSourceDescription? { get }
```

## Discussion

If this property returns `nil`, the port doesn’t support selecting between multiple data sources.

## See Also

### Managing a port’s data sources

- [`dataSources`](datasources.md) — The available data sources for the port.
- [`preferredDataSource`](preferreddatasource.md) — The preferred audio data source for the port.
- [`setPreferredDataSource(_:)`](setpreferreddatasource(__)~1f11fb.md) — Sets the preferred audio data source for the port.
