---
title: "unusedTrackID()"
path: /documentation/avfoundation/avcomposition/unusedtrackid()
url: https://developer.apple.com/documentation/avfoundation/avcomposition/unusedtrackid()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# unusedTrackID()

*Instance Method*

Returns an identifier that no other tracks in the asset use.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func unusedTrackID() -> CMPersistentTrackID
```

## Return Value

An unused [`CMPersistentTrackID`](../../coremedia/cmpersistenttrackid.md) value.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.
