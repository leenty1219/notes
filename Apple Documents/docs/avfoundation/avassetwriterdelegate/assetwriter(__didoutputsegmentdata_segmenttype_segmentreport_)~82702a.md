---
title: "assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)"
path: /documentation/avfoundation/avassetwriterdelegate/assetwriter(_:didoutputsegmentdata:segmenttype:segmentreport:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterdelegate/assetwriter(_:didoutputsegmentdata:segmenttype:segmentreport:)
kind: method
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)

*Instance Method*

Tells the delegate that the asset writer output segment data and a report.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
optional func assetWriter(_ writer: AVAssetWriter, didOutputSegmentData segmentData: Data, segmentType: AVAssetSegmentType, segmentReport: AVAssetSegmentReport?)
```

## Parameters

- `writer`: The asset writer that output segment data.
- `segmentData`: The data for the segment.
- `segmentType`: The type of segment data.
- `segmentReport`: A report for the segment data.

## Discussion

The asset writer stops normal file writing when you implement this method.

## See Also

### Responding to segment output

- [`assetWriter(_:didOutputSegmentData:segmentType:)`](assetwriter(__didoutputsegmentdata_segmenttype_)~6a966f.md) — Tells the delegate that the asset writer output segment data.
- [`AVAssetSegmentReport`](../avassetsegmentreport.md) — An object that provides information about segment data.
