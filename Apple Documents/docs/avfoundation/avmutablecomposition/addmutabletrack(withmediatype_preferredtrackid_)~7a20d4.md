---
title: "addMutableTrack(withMediaType:preferredTrackID:)"
path: /documentation/avfoundation/avmutablecomposition/addmutabletrack(withmediatype:preferredtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/addmutabletrack(withmediatype:preferredtrackid:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# addMutableTrack(withMediaType:preferredTrackID:)

*Instance Method*

Adds an empty track to a composition.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func addMutableTrack(withMediaType mediaType: AVMediaType, preferredTrackID: CMPersistentTrackID) -> AVMutableCompositionTrack?
```

## Parameters

- `mediaType`: The media type of the new track.
- `preferredTrackID`: The preferred track ID for the new track. The system generates a unique ID if the value you specify isn’t available. If you don’t need to specify a preferred track ID, pass [`kCMPersistentTrackID_Invalid`](../../coremedia/kcmpersistenttrackid_invalid.md), and the system generates an appropriate identifier.

## Return Value

A new mutable composition track.

## See Also

### Managing composition tracks

- [`mutableTrack(compatibleWith:)`](mutabletrack(compatiblewith_)~0750f8.md) — Returns a composition track into which you can insert any time range of the specified asset track.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes a specified track from the composition.
