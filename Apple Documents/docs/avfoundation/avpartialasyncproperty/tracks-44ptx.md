---
title: "tracks"
path: /documentation/avfoundation/avpartialasyncproperty/tracks-44ptx
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/tracks-44ptx
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# tracks

*Type Property*

The tracks an asset contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var tracks: AVAsyncProperty<Root, [AVAssetTrack]> { get }
```

## Mentioned in

- [Loading media data asynchronously](../loading-media-data-asynchronously.md)

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading tracks

- [`findCompatibleTrack(for:completionHandler:)`](../avurlasset/findcompatibletrack(for_completionhandler_)~1eecc2.md) — Loads an asset track from which you can insert any time range into the composition track.
