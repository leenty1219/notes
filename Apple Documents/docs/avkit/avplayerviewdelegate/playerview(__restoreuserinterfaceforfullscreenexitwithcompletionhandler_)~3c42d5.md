---
title: "playerView(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)"
path: /documentation/avkit/avplayerviewdelegate/playerview(_:restoreuserinterfaceforfullscreenexitwithcompletionhandler:)
url: https://developer.apple.com/documentation/avkit/avplayerviewdelegate/playerview(_:restoreuserinterfaceforfullscreenexitwithcompletionhandler:)
kind: method
module: AVKit
platforms: "macOS 12.0+"
---

# playerView(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)

*Instance Method*

Tells the delegate to restore the app’s user interface when exiting full-screen mode.

**Availability:** macOS 12.0+

```swift
optional func playerView(_ playerView: AVPlayerView, restoreUserInterfaceForFullScreenExitWithCompletionHandler completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: macOS*

```swift
optional func playerViewRestoreUserInterfaceForFullScreenExit(_ playerView: AVPlayerView) async -> Bool
```
*Platforms: macOS*

## Parameters

- `playerView`: The player view.
- `completionHandler`: You must call the completion handler with a value of `true` to allow the system to finish restoring your app’s user interface.

## See Also

### Responding to full-screen events

- [`playerViewWillEnterFullScreen(_:)`](playerviewwillenterfullscreen(__)~2a5980.md) — Tells the delegate that the player view is about to enter full-screen mode.
- [`playerViewDidEnterFullScreen(_:)`](playerviewdidenterfullscreen(__)~68e677.md) — Tells the delegate that the player view entered full-screen mode.
- [`playerViewWillExitFullScreen(_:)`](playerviewwillexitfullscreen(__)~49f726.md) — Tells the delegate that the player view is about to exit full-screen mode.
- [`playerViewDidExitFullScreen(_:)`](playerviewdidexitfullscreen(__)~ee2dea.md) — Tells the delegate that the player view exited full-screen mode.
