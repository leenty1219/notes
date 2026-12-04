---
title: "estimatedDataRate"
path: /documentation/avfoundation/avmutablemovietrack/estimateddatarate
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/estimateddatarate
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# estimatedDataRate

*Instance Property*

The estimated data rate, in bits per second, of the media that the track references.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var estimatedDataRate: Float { get }
```

## See Also

### Accessing temporal information

- [`timeRange`](timerange.md) — The time range of the track within the overall timeline of the asset.
- [`timescale`](timescale.md) — The time scale for tracks that contain the `moov` atom.
- [`naturalTimeScale`](naturaltimescale.md) — The natural time scale of the media that a track references.
- [`samplePresentationTime(forTrackTime:)`](samplepresentationtime(fortracktime_)~d48de7.md) — Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time.
