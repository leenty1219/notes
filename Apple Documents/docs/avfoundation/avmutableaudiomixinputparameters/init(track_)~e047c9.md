---
title: "init(track:)"
path: /documentation/avfoundation/avmutableaudiomixinputparameters/init(track:)
url: https://developer.apple.com/documentation/avfoundation/avmutableaudiomixinputparameters/init(track:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(track:)

*Initializer*

Creates a mutable input parameters object for a given track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(track: AVAssetTrack?)
```

## Parameters

- `track`: The track to associate with the input parameters object.

## Return Value

A mutable input parameters object with no volume ramps and [`trackID`](trackid.md) set to `track`’s identifier.
