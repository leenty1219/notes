---
title: "resetForReading(timeRanges:)"
path: /documentation/avfoundation/avassetreaderoutput/randomaccesscontroller/resetforreading(timeranges:)
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/randomaccesscontroller/resetforreading(timeranges:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# resetForReading(timeRanges:)

*Instance Method*

Starts reading over with a new set of time ranges.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func resetForReading(timeRanges: [CMTimeRange])
```

## Parameters

- `timeRanges`: The time ranges to read

## See Also

### Configuring a controller

- [`markConfigurationAsFinal()`](markconfigurationasfinal().md) — Informs the provider that no more reconfiguration of time ranges is necessary and allows the attached AVAssetReader to advance to `AVAssetReaderStatus/completed`.
