---
title: "playerViewDidEnterFullScreen(_:)"
path: /documentation/avkit/avplayerviewdelegate/playerviewdidenterfullscreen(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewdelegate/playerviewdidenterfullscreen(_:)
kind: method
module: AVKit
platforms: "macOS 12.0+"
---

# playerViewDidEnterFullScreen(_:)

*Instance Method*

Tells the delegate that the player view entered full-screen mode.

**Availability:** macOS 12.0+

```swift
optional func playerViewDidEnterFullScreen(_ playerView: AVPlayerView)
```

## Parameters

- `playerView`: The player view.

## See Also

### Responding to full-screen events

- [`playerViewWillEnterFullScreen(_:)`](playerviewwillenterfullscreen(__)~2a5980.md) — Tells the delegate that the player view is about to enter full-screen mode.
- [`playerViewWillExitFullScreen(_:)`](playerviewwillexitfullscreen(__)~49f726.md) — Tells the delegate that the player view is about to exit full-screen mode.
- [`playerViewDidExitFullScreen(_:)`](playerviewdidexitfullscreen(__)~ee2dea.md) — Tells the delegate that the player view exited full-screen mode.
- [`playerView(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)`](playerview(__restoreuserinterfaceforfullscreenexitwithcompletionhandler_)~3c42d5.md) — Tells the delegate to restore the app’s user interface when exiting full-screen mode.
