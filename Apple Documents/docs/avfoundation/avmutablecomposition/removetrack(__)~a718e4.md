---
title: "removeTrack(_:)"
path: /documentation/avfoundation/avmutablecomposition/removetrack(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/removetrack(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removeTrack(_:)

*Instance Method*

Removes a specified track from the composition.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func removeTrack(_ track: AVCompositionTrack)
```

## Parameters

- `track`: The track to remove.

## Discussion

When you remove a track, the system sets its composition value to nil.

## See Also

### Managing composition tracks

- [`mutableTrack(compatibleWith:)`](mutabletrack(compatiblewith_)~0750f8.md) — Returns a composition track into which you can insert any time range of the specified asset track.
- [`addMutableTrack(withMediaType:preferredTrackID:)`](addmutabletrack(withmediatype_preferredtrackid_)~7a20d4.md) — Adds an empty track to a composition.
