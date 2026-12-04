---
title: "isValid(for:assetDuration:timeRange:validationDelegate:)"
path: /documentation/avfoundation/avvideocomposition/isvalid(for:assetduration:timerange:validationdelegate:)
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/isvalid(for:assetduration:timerange:validationdelegate:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# isValid(for:assetDuration:timeRange:validationDelegate:)

*Instance Method*

Indicates whether the time ranges of the composition’s instructions conform to validation requirements.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func isValid(for tracks: [AVAssetTrack], assetDuration duration: CMTime, timeRange: CMTimeRange, validationDelegate: (any AVVideoCompositionValidationHandling)?) -> Bool
```

## Parameters

- `tracks`: Pass a reference to an asset’s tracks if you wish to validate the track IDs of the layer instructions against the asset’s tracks. Pass `nil` to skip that validation. This method throws an exception if the tracks aren’t all from the same asset.
- `duration`: Pass the asset duration to validate the time ranges of the instructions. Pass [`invalid`](../../coremedia/cmtime/invalid.md) to skip that validation.
- `timeRange`: The composition only validates those instructions with time ranges that overlap with the specified time range. To validate all instructions that the composition may use for playback or other processing, regardless of time range, pass `CMTimeRange(start: .zero, end: .positiveInfinity)`.
- `validationDelegate`: A delegate that handles validation requests. May be `nil`.

## Return Value

[`true`](../../swift/true.md) if the validation succeeds; otherwise; [`false`](../../swift/false.md).

## See Also

### Validating the time range

- [`AVVideoCompositionValidationHandling`](../avvideocompositionvalidationhandling.md) — Methods you can implement to indicate whether validation of a video composition should continue after specific errors are found.
- [`determineValidity(for:timeRange:validationDelegate:completionHandler:)`](determinevalidity(for_timerange_validationdelegate_completionhandler_)~31dd21.md) — Determines whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*
- [`isValid(for:timeRange:validationDelegate:)`](isvalid(for_timerange_validationdelegate_)~c94386.md) — Indicates whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*
