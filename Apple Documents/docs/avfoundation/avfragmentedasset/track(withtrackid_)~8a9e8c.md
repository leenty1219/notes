---
title: "track(withTrackID:)"
path: /documentation/avfoundation/avfragmentedasset/track(withtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedasset/track(withtrackid:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# track(withTrackID:)

*Instance Method*

Returns a track that contains the specified identifier.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func track(withTrackID trackID: CMPersistentTrackID) -> AVFragmentedAssetTrack?
```

## Parameters

- `trackID`: The identifier of the track to return.

## Return Value

A fragmented asset track, or `nil` if no track with the specified identifier is available.

## Discussion

Apple discourages the use of this method in iOS 15, tvOS 15, and macOS 12 or later. Load a track asynchronously using [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) instead.

You may call this method without blocking the current thread after you’ve asynchronously loaded the [`tracks`](../avasset/tracks.md) property.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks an asset contains. *(deprecated)*
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that present media of a specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that present media of a specified characteristic. *(deprecated)*
