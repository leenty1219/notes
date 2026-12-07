---
title: "assetWriter(_:didOutputSegmentData:segmentType:)"
path: /documentation/avfoundation/avassetwriterdelegate/assetwriter(_:didoutputsegmentdata:segmenttype:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterdelegate/assetwriter(_:didoutputsegmentdata:segmenttype:)
kind: method
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# assetWriter(_:didOutputSegmentData:segmentType:)

*Instance Method*

Tells the delegate that the asset writer output segment data.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
optional func assetWriter(_ writer: AVAssetWriter, didOutputSegmentData segmentData: Data, segmentType: AVAssetSegmentType)
```

## Parameters

- `writer`: The asset writer that output segment data.
- `segmentData`: The data for the segment.
- `segmentType`: The type of segment data.

## See Also

### Responding to segment output

- [`assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)`](assetwriter(__didoutputsegmentdata_segmenttype_segmentreport_)~82702a.md) — Tells the delegate that the asset writer output segment data and a report.
- [`AVAssetSegmentReport`](../avassetsegmentreport.md) — An object that provides information about segment data.
