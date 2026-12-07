---
title: "segment(forTrackTime:)"
path: /documentation/avfoundation/avassettrack/segment(fortracktime:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/segment(fortracktime:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# segment(forTrackTime:)

*Instance Method*

Retrieves a segment with a target time range that contains, or is closest to, the specified track time.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func segment(forTrackTime trackTime: CMTime) -> AVAssetTrackSegment?
```

## Parameters

- `trackTime`: The track time for which you want the segment.

## Return Value

The track segment matching, or closest to, the specied time.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load a segment asynchronously using [`loadSegment(forTrackTime:completionHandler:)`](loadsegment(fortracktime_completionhandler_)~2dcdd0.md) instead.
