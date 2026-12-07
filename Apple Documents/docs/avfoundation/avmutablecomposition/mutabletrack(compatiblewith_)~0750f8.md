---
title: "mutableTrack(compatibleWith:)"
path: /documentation/avfoundation/avmutablecomposition/mutabletrack(compatiblewith:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/mutabletrack(compatiblewith:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# mutableTrack(compatibleWith:)

*Instance Method*

Returns a composition track into which you can insert any time range of the specified asset track.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func mutableTrack(compatibleWith track: AVAssetTrack) -> AVMutableCompositionTrack?
```

## Parameters

- `track`: The asset track to find a composition track for.

## Return Value

A mutable composition track, of `nil` if a compatible track isn’t available.

## Discussion

To optimize performance, limit the number of tracks to only what you need to present media data in parallel. To present media data of the same type serially, even from multiple assets, use a single track of that media type. You use this method to identify a suitable existing target track for an insertion.

If there’s no compatible track available, you can create a new track of the same media type as `track` using [`addMutableTrack(withMediaType:preferredTrackID:)`](addmutabletrack(withmediatype_preferredtrackid_)~7a20d4.md).

This method is the counterpart to [`compatibleTrack(for:)`](../avurlasset/compatibletrack(for_)~810491.md) on [`AVAsset`](../avasset.md).

## See Also

### Managing composition tracks

- [`addMutableTrack(withMediaType:preferredTrackID:)`](addmutabletrack(withmediatype_preferredtrackid_)~7a20d4.md) — Adds an empty track to a composition.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes a specified track from the composition.
