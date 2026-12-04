---
title: "sourceTimeRanges"
path: /documentation/avfoundation/avassetwriterinputpassdescription/sourcetimeranges
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputpassdescription/sourcetimeranges
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# sourceTimeRanges

*Instance Property*

An array of time ranges.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var sourceTimeRanges: [NSValue] { get }
```

## Discussion

Each element in the array is an [`NSValue`](../../foundation/nsvalue.md) object that wraps a [`CMTimeRange`](../../coremedia/cmtimerange.md) structure that represents one source time range. The value of this property is suitable to pass to the [`reset(forReadingTimeRanges:)`](../avassetreaderoutput/reset(forreadingtimeranges_)~830575.md) method of [`AVAssetReaderOutput`](../avassetreaderoutput.md).
