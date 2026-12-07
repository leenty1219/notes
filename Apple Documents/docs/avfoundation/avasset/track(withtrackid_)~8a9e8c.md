---
title: "track(withTrackID:)"
path: /documentation/avfoundation/avasset/track(withtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avasset/track(withtrackid:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# track(withTrackID:)

*Instance Method*

Returns a track that contains the specified identifier.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func track(withTrackID trackID: CMPersistentTrackID) -> AVAssetTrack?
```

## Parameters

- `trackID`: The identifier of the track to retrieve.

## Return Value

An asset track, or `nil` if there is no track with the identifier.

## Discussion

You can call this method without blocking the current thread when the data in the [`tracks`](tracks.md) property is already loaded.
