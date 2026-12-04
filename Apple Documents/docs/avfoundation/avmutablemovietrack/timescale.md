---
title: "timescale"
path: /documentation/avfoundation/avmutablemovietrack/timescale
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/timescale
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# timescale

*Instance Property*

The time scale for tracks that contain the `moov` atom.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var timescale: CMTimeScale { get set }
```

## Discussion

The default media time is `0`. Set this property on any new, empty tracks before any edits are performed on the track.

## See Also

### Accessing temporal information

- [`timeRange`](timerange.md) — The time range of the track within the overall timeline of the asset.
- [`naturalTimeScale`](naturaltimescale.md) — The natural time scale of the media that a track references.
- [`estimatedDataRate`](estimateddatarate.md) — The estimated data rate, in bits per second, of the media that the track references.
- [`samplePresentationTime(forTrackTime:)`](samplepresentationtime(fortracktime_)~d48de7.md) — Maps the specified track time through the appropriate time mapping and returns the resulting sample presentation time.
