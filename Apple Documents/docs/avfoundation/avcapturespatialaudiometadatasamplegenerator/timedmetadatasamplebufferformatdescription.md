---
title: "timedMetadataSampleBufferFormatDescription"
path: /documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator/timedmetadatasamplebufferformatdescription
url: https://developer.apple.com/documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator/timedmetadatasamplebufferformatdescription
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# timedMetadataSampleBufferFormatDescription

*Instance Property*

Returns the format description of the sample buffer returned from the [`newTimedMetadataSampleBufferAndResetAnalyzer()`](newtimedmetadatasamplebufferandresetanalyzer().md) method.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var timedMetadataSampleBufferFormatDescription: CMFormatDescription { get }
```

## Discussion

Use this format description when creating your [`AVAssetWriter`](../avassetwriter.md) track for spatial audio timed metadata.

## See Also

### Analyzing audio samples

- [`analyzeAudioSample(_:)`](analyzeaudiosample(__)~9b1f85.md) — Analyzes the provided audio sample buffer for its contribution to the spatial audio timed metadata value.
- [`newTimedMetadataSampleBufferAndResetAnalyzer()`](newtimedmetadatasamplebufferandresetanalyzer().md) — Creates a sample buffer containing a spatial audio timed metadata sample computed from all analyzed audio buffers, and resets the analyzer to its initial state.
- [`resetAnalyzer()`](resetanalyzer().md) — Calling this method resets the analyzer to its initial state so that a new run of audio sample buffers can be analyzed.
