---
title: "samplePresentationTime(forTrackTime:)"
path: /documentation/avfoundation/avassettrack/samplepresentationtime(fortracktime:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/samplepresentationtime(fortracktime:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# samplePresentationTime(forTrackTime:)

*Instance Method*

Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func samplePresentationTime(forTrackTime trackTime: CMTime) -> CMTime
```

## Parameters

- `trackTime`: The track time for which to request the sample presentation time.

## Return Value

The sample presentation time corresponding to the specified time; otherwise [`invalid`](../../coremedia/cmtime/invalid.md) if the time is out of range.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load a sample presentation time asynchronously using [`loadSamplePresentationTime(forTrackTime:completionHandler:)`](loadsamplepresentationtime(fortracktime_completionhandler_)~816b35.md) instead.
