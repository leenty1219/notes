---
title: "tracks(withMediaType:)"
path: /documentation/avfoundation/avasset/tracks(withmediatype:)
url: https://developer.apple.com/documentation/avfoundation/avasset/tracks(withmediatype:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# tracks(withMediaType:)

*Instance Method*

Returns tracks that contain media of a specified type.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func tracks(withMediaType mediaType: AVMediaType) -> [AVAssetTrack]
```

## Parameters

- `mediaType`: The media type of the tracks to return.

## Return Value

An array of tracks, which is empty if there are no tracks with the media type.

## Discussion

\You can call this method without blocking the current thread when the data in the [`tracks`](tracks.md) property is already loaded.
