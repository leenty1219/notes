---
title: "loadTrack(withTrackID:completionHandler:)"
path: /documentation/avfoundation/avasset/loadtrack(withtrackid:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avasset/loadtrack(withtrackid:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# loadTrack(withTrackID:completionHandler:)

*Instance Method*

Loads a track that contains the specified identifier.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func loadTrack(withTrackID trackID: CMPersistentTrackID, completionHandler: @escaping @Sendable (AVAssetTrack?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func loadTrack(withTrackID trackID: CMPersistentTrackID) async throws -> AVAssetTrack?
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `trackID`: The identifier of the track to load.
- `completionHandler`: A callback that the system invokes after it finishes the loading request. It passes the completion handler the following parameters:

  - **track**: The loaded track, or `nil` if no track with the specified identifier exists or if an error occurs.
- **error**: An error object if the request fails; otherwise, `nil`.

## See Also

### Loading tracks

- [`tracks`](../avpartialasyncproperty/tracks-48zyw.md) — The tracks of media that an asset contains.
- [`loadTracks(withMediaType:completionHandler:)`](loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.
- [`findUnusedTrackID(completionHandler:)`](findunusedtrackid(completionhandler_)~e09cc2.md) — Loads an identifier that no other track in the asset uses.
