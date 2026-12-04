---
title: "playbackCoordinator(_:didIssue:completionHandler:)"
path: /documentation/avfoundation/avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(_:didissue:completionhandler:)-73p3a
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinatorplaybackcontroldelegate/playbackcoordinator(_:didissue:completionhandler:)-73p3a
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# playbackCoordinator(_:didIssue:completionHandler:)

*Instance Method*

Tells the delegate to match the playback rate to that of the group when the rate is nonzero.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func playbackCoordinator(_ coordinator: AVDelegatingPlaybackCoordinator, didIssue playCommand: AVDelegatingPlaybackCoordinatorPlayCommand, completionHandler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func playbackCoordinator(_ coordinator: AVDelegatingPlaybackCoordinator, didIssue playCommand: AVDelegatingPlaybackCoordinatorPlayCommand) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `coordinator`: The playback coordinator that issues the command.
- `playCommand`: The command to execute. Before performing it, verify that its [`expectedCurrentItemIdentifier`](../avdelegatingplaybackcoordinatorplaybackcontrolcommand/expectedcurrentitemidentifier.md) property value matches the item that you’re currently playing. If the command isn’t valid for the current item, ignore it and call the completion handler.
- `completionHandler`: A completion handler that your app must call when it finishes handling the command, either successfully or after beginning a suspension if it can’t handle the command currently.

## See Also

### Responding to commands

- [`playbackCoordinator(_:didIssue:completionHandler:)`](playbackcoordinator(__didissue_completionhandler_)-56t01~80de26.md) — Tells the delegate to pause playback.
- [`playbackCoordinator(_:didIssue:completionHandler:)`](playbackcoordinator(__didissue_completionhandler_)-4fk8y~0cffd8.md) — Tells the delegate to seek to a new time.
- [`playbackCoordinator(_:didIssue:completionHandler:)`](playbackcoordinator(__didissue_completionhandler_)-btle~9dffa5.md) — Tells the delegate to expect playback soon and to start buffering media data in preparation.
