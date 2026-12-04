---
title: "markConfigurationAsFinal()"
path: /documentation/avfoundation/avassetreaderoutput/randomaccesscontroller/markconfigurationasfinal()
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/randomaccesscontroller/markconfigurationasfinal()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# markConfigurationAsFinal()

*Instance Method*

Informs the provider that no more reconfiguration of time ranges is necessary and allows the attached AVAssetReader to advance to `AVAssetReaderStatus/completed`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func markConfigurationAsFinal()
```

## See Also

### Configuring a controller

- [`resetForReading(timeRanges:)`](resetforreading(timeranges_)~ba3c1d.md) — Starts reading over with a new set of time ranges.
