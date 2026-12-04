---
title: "beginTrimming(completionHandler:)"
path: /documentation/avkit/avplayerviewcontroller/begintrimming(completionhandler:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/begintrimming(completionhandler:)
kind: method
module: AVKit
platforms: "visionOS 1.0+"
---

# beginTrimming(completionHandler:)

*Instance Method*

Presents the system trimming interface controls inside the player view.

**Availability:** visionOS 1.0+

```swift
func beginTrimming(completionHandler handler: ((Bool) -> Void)? = nil)
```
*Platforms: visionOS*

```swift
func beginTrimming() async -> Bool
```
*Platforms: visionOS*

## Parameters

- `handler`: A completion handler that the system calls with a Boolean value that indicates whether the user completed the trim operation, or if they canceled it.

## Mentioned in

- [Trimming and exporting media in visionOS](../trimming-and-exporting-media-in-visionos.md)

## Discussion

After trimming is complete, you can access the trimmed range by querying the [`forwardPlaybackEndTime`](../../avfoundation/avplayeritem/forwardplaybackendtime.md) and [`reversePlaybackEndTime`](../../avfoundation/avplayeritem/reverseplaybackendtime.md) properties on the [`AVPlayerItem`](../../avfoundation/avplayeritem.md).

For more information on supporting trimming in your app, see [Trimming and exporting media in visionOS](../trimming-and-exporting-media-in-visionos.md).

## See Also

### Presenting the visionOS trimming UI

- [`canBeginTrimming`](canbegintrimming.md) — A Boolean value that indicates whether the current media supports trimming.
