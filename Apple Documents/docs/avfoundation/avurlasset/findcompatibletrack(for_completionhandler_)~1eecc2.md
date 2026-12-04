---
title: "findCompatibleTrack(for:completionHandler:)"
path: /documentation/avfoundation/avurlasset/findcompatibletrack(for:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avurlasset/findcompatibletrack(for:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# findCompatibleTrack(for:completionHandler:)

*Instance Method*

Loads an asset track from which you can insert any time range into the composition track.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func findCompatibleTrack(for compositionTrack: AVCompositionTrack, completionHandler: @escaping @Sendable (AVAssetTrack?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func findCompatibleTrack(for compositionTrack: AVCompositionTrack) async throws -> AVAssetTrack?
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `compositionTrack`: A composition track to request an asset track for.
- `completionHandler`: A callback the system invokes after it finishes the request. The system calls the completion handler with the following arguments:

  - **track**: The compatible asset track, or `nil` if there isn’t one or an error occurs.
- **error**: An error object if the request fails; otherwise, `nil`.

## Discussion

This method is the logical complement of [`mutableTrack(compatibleWith:)`](../avmutablecomposition/mutabletrack(compatiblewith_)~0750f8.md).

## See Also

### Loading tracks

- [`tracks`](../avpartialasyncproperty/tracks-44ptx.md) — The tracks an asset contains.
