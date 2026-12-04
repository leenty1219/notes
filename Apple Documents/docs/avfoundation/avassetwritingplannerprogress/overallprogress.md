---
title: "overallProgress"
path: /documentation/avfoundation/avassetwritingplannerprogress/overallprogress
url: https://developer.apple.com/documentation/avfoundation/avassetwritingplannerprogress/overallprogress
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# overallProgress

*Instance Property*

The overall progress across all tracks.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var overallProgress: Float { get }
```

## Discussion

Returns a float value between 0.0 and 1.0 representing the overall progress. This is calculated as the average progress of all tracks weighted by their durations.

## See Also

### Getting progress

- [`progress(forTrack:)`](progress(fortrack_)~79220a.md) — Returns the progress for a specific track identified by its assemblyTrackID.
- [`progress(forTrack:)`](progress(fortrack_)~79220a.md) — Returns the progress for a specific track identified by its assemblyTrackID.
