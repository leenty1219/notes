---
title: "timeRange"
path: /documentation/avfoundation/avassettrack/timerange
url: https://developer.apple.com/documentation/avfoundation/avassettrack/timerange
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# timeRange

*Instance Property*

The time range of the track within the overall timeline of the asset.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var timeRange: CMTimeRange { get }
```

## Discussion

If the start of the time range is greater than [`zero`](../../coremedia/cmtime/zero.md), the track doesn’t initially have media data to present. This condition may occur when the media delays an audio track to align the start of audio with a specific video frame. You can test for this as the example below shows:

**Swift**

```swift
if track.timeRange.start > .zero {
    // Delayed start.
}
```

**Objective-C**

```objc
if CMTIME_COMPARE_INLINE(track.timeRange.start, >, kCMTimeZero) {
    // Delayed start.
}
```
