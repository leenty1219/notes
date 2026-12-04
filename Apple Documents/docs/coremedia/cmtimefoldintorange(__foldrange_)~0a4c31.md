---
title: "CMTimeFoldIntoRange(_:foldRange:)"
path: /documentation/coremedia/cmtimefoldintorange(_:foldrange:)
url: https://developer.apple.com/documentation/coremedia/cmtimefoldintorange(_:foldrange:)
kind: func
module: Core Media
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeFoldIntoRange(_:foldRange:)

*Function*

Folds a time into a time range.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeFoldIntoRange(_ time: CMTime, foldRange: CMTimeRange) -> CMTime
```

## Parameters

- `time`: The time to fold.
- `foldRange`: The time range into which to fold the time.

## Return Value

A time that represents the translated duration.

## See Also

### Functions

- [`CMVideoFormatDescriptionGetHEVCParameterSetAtIndex(_:parameterSetIndex:parameterSetPointerOut:parameterSetSizeOut:parameterSetCountOut:nalUnitHeaderLengthOut:)`](cmvideoformatdescriptiongethevcparametersetatindex(__parametersetindex_parametersetpointerout_parametersetsizeout_parame~77b9cb.md) — Returns a parameter set contained in an HEVC (H.265) format description.
