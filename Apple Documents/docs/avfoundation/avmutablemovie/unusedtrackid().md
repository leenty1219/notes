---
title: "unusedTrackID()"
path: /documentation/avfoundation/avmutablemovie/unusedtrackid()
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/unusedtrackid()
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# unusedTrackID()

*Instance Method*

Returns an identifier that no other tracks in the asset use.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func unusedTrackID() -> CMPersistentTrackID
```

## Return Value

An unused [`CMPersistentTrackID`](../../coremedia/cmpersistenttrackid.md) value.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a movie contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Retrieve tracks in the movie that present media of the specified characteristic.
