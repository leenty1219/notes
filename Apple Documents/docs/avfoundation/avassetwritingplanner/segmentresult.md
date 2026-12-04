---
title: "AVAssetWritingPlanner.SegmentResult"
path: /documentation/avfoundation/avassetwritingplanner/segmentresult
url: https://developer.apple.com/documentation/avfoundation/avassetwritingplanner/segmentresult
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVAssetWritingPlanner.SegmentResult

*Enumeration*

Result type for manual segment completion control.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
enum SegmentResult
```

## Overview

Return this type from the segment handler to explicitly control how each segment completes, including saving custom client state for resumable exports or canceling segments.

## Topics

### Completion Options

- [`AVAssetWritingPlanner.SegmentResult.success`](segmentresult/success.md) — Finish the segment successfully without saving state.
- [`AVAssetWritingPlanner.SegmentResult.successWithState(_:)`](segmentresult/successwithstate(__)~26bfdb.md) — Finish the segment successfully with custom client state.
- [`AVAssetWritingPlanner.SegmentResult.cancelled`](segmentresult/cancelled.md) — Cancel the current segment while allowing future resumption.
