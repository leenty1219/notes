---
title: "loadTracks(withMediaType:completionHandler:)"
path: /documentation/avfoundation/avmutablecomposition/loadtracks(withmediatype:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/loadtracks(withmediatype:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# loadTracks(withMediaType:completionHandler:)

*Instance Method*

Loads tracks that contain media of a specified type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func loadTracks(withMediaType mediaType: AVMediaType, completionHandler: @escaping @Sendable ([AVMutableCompositionTrack]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func loadTracks(withMediaType mediaType: AVMediaType) async throws -> [AVMutableCompositionTrack]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `mediaType`: The media type of the tracks to load.
- `completionHandler`: A callback that the system invokes after it finishes the loading operation. It passes the completion handler the following parameters:

  - **tracks**: An array of tracks, which may be empty if no tracks with the specified media type exist. The value is `nil` if an error occurs.
- **error**: An error object if the request fails; otherwise, `nil`.

## See Also

### Loading tracks

- [`tracks`](../avpartialasyncproperty/tracks-92p4a.md) — The tracks that a composition contains.
- [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.
