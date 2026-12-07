---
title: "compatibleTrack(for:)"
path: /documentation/avfoundation/avurlasset/compatibletrack(for:)
url: https://developer.apple.com/documentation/avfoundation/avurlasset/compatibletrack(for:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# compatibleTrack(for:)

*Instance Method*

Returns an asset track from which you can insert any time range into a given composition track.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func compatibleTrack(for compositionTrack: AVCompositionTrack) -> AVAssetTrack?
```

## Parameters

- `compositionTrack`: The composition track.

## Return Value

An asset track managed by the asset from which any time range can be inserted into a given composition track.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load compatible tracks asynchronously using [`findCompatibleTrack(for:completionHandler:)`](findcompatibletrack(for_completionhandler_)~1eecc2.md) instead.

This method is the logical complement of [`mutableTrack(compatibleWith:)`](../avmutablecomposition/mutabletrack(compatiblewith_)~0750f8.md).
