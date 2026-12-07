---
title: "AVAssetWritingPlanner.SegmentResult.success"
path: /documentation/avfoundation/avassetwritingplanner/segmentresult/success
url: https://developer.apple.com/documentation/avfoundation/avassetwritingplanner/segmentresult/success
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetWritingPlanner.SegmentResult.success

*Case*

Finish the segment successfully without saving state.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
case success
```

## Discussion

Use this case when the segment completed successfully and you don’t need to save any custom state for resumption.

This is equivalent to calling `finish()` on the segment request.

## See Also

### Completion Options

- [`AVAssetWritingPlanner.SegmentResult.successWithState(_:)`](successwithstate(__)~26bfdb.md) — Finish the segment successfully with custom client state.
- [`AVAssetWritingPlanner.SegmentResult.cancelled`](cancelled.md) — Cancel the current segment while allowing future resumption.
