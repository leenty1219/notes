---
title: "loadTracks(withMediaCharacteristic:completionHandler:)"
path: /documentation/avfoundation/avfragmentedmovie/loadtracks(withmediacharacteristic:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovie/loadtracks(withmediacharacteristic:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# loadTracks(withMediaCharacteristic:completionHandler:)

*Instance Method*

Loads tracks that contain media of a specified characteristic.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
func loadTracks(withMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic, completionHandler: @escaping @Sendable ([AVFragmentedMovieTrack]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func loadTracks(withMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic) async throws -> [AVFragmentedMovieTrack]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `mediaCharacteristic`: The media characteristic of the tracks to load.
- `completionHandler`: A callback that the system invokes after it finishes the loading request. It passes the completion handler the following parameters:

  - **tracks**: An array of tracks, which may be empty if no tracks with the specified media characteristic exist. The value is `nil` if an error occurs.
- **error**: An error object if the request fails; otherwise, `nil`.

## See Also

### Loading tracks

- [`tracks`](../avpartialasyncproperty/tracks-7fr6q.md) — The tracks that a movie contains.
- [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
