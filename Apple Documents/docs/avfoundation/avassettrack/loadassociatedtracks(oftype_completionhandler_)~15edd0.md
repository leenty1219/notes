---
title: "loadAssociatedTracks(ofType:completionHandler:)"
path: /documentation/avfoundation/avassettrack/loadassociatedtracks(oftype:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/loadassociatedtracks(oftype:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# loadAssociatedTracks(ofType:completionHandler:)

*Instance Method*

Loads associated tracks that have the specified association type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func loadAssociatedTracks(ofType trackAssociationType: AVAssetTrack.AssociationType, completionHandler: @escaping @Sendable ([AVAssetTrack]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func loadAssociatedTracks(ofType trackAssociationType: AVAssetTrack.AssociationType) async throws -> [AVAssetTrack]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `trackAssociationType`: The track association type to load tracks for.
- `completionHandler`: A callback that the system invokes after it finishes the loading request. It passes the completion handler the following parameters:

  - **tracks**: The array of associated tracks, which may be empty if there are no tracks for the specified association type. The value is `nil` if an error occurs.
- **error**: An error object if the request fails; otherwise, `nil`.

## See Also

### Loading track associations

- [`availableTrackAssociationTypes`](../avpartialasyncproperty/availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
