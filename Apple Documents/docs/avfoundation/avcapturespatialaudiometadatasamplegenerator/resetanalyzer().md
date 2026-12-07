---
title: "resetAnalyzer()"
path: /documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator/resetanalyzer()
url: https://developer.apple.com/documentation/avfoundation/avcapturespatialaudiometadatasamplegenerator/resetanalyzer()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# resetAnalyzer()

*Instance Method*

Calling this method resets the analyzer to its initial state so that a new run of audio sample buffers can be analyzed.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func resetAnalyzer()
```

## Discussion

Call this method if you need to abort generating the audio timed metadata buffer for audio already provided to [`analyzeAudioSample(_:)`](analyzeaudiosample(__)~9b1f85.md).

## See Also

### Analyzing audio samples

- [`analyzeAudioSample(_:)`](analyzeaudiosample(__)~9b1f85.md) — Analyzes the provided audio sample buffer for its contribution to the spatial audio timed metadata value.
- [`newTimedMetadataSampleBufferAndResetAnalyzer()`](newtimedmetadatasamplebufferandresetanalyzer().md) — Creates a sample buffer containing a spatial audio timed metadata sample computed from all analyzed audio buffers, and resets the analyzer to its initial state.
- [`timedMetadataSampleBufferFormatDescription`](timedmetadatasamplebufferformatdescription.md) — Returns the format description of the sample buffer returned from the [`newTimedMetadataSampleBufferAndResetAnalyzer()`](newtimedmetadatasamplebufferandresetanalyzer().md) method.
