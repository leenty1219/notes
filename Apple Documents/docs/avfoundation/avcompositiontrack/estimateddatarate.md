---
title: "estimatedDataRate"
path: /documentation/avfoundation/avcompositiontrack/estimateddatarate
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/estimateddatarate
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# estimatedDataRate

*Instance Property*

The estimated data rate, in bits per second, of the media that the track references.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var estimatedDataRate: Float { get }
```

## See Also

### Accessing temporal information

- [`timeRange`](timerange.md) — The time range of the track within the overall timeline of the asset.
- [`naturalTimeScale`](naturaltimescale.md) — The natural time scale of the media that a track references.
- [`samplePresentationTime(forTrackTime:)`](samplepresentationtime(fortracktime_)~d48de7.md) — Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time.
