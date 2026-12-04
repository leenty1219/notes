---
title: "tracks(withMediaType:)"
path: /documentation/avfoundation/avfragmentedasset/tracks(withmediatype:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedasset/tracks(withmediatype:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# tracks(withMediaType:)

*Instance Method*

Returns tracks that present media of a specified type.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func tracks(withMediaType mediaType: AVMediaType) -> [AVFragmentedAssetTrack]
```

## Parameters

- `mediaType`: The media type according to which the asset filters its tracks. For valid values see [`AVMediaType`](../avmediatype.md).

## Return Value

An array of tracks of a specific media characteristic.

## Discussion

Apple discourages the use of this method in iOS 15, tvOS 15, and macOS 12 or later. Load tracks asynchronously using [`loadTracks(withMediaType:completionHandler:)`](loadtracks(withmediatype_completionhandler_)~81905a.md) instead.

You may call this method without blocking the current thread after you’ve asynchronously loaded the [`tracks`](../avasset/tracks.md) property.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks an asset contains. *(deprecated)*
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that present media of a specified characteristic. *(deprecated)*
