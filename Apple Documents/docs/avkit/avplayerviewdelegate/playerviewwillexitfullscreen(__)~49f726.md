---
title: "playerViewWillExitFullScreen(_:)"
path: /documentation/avkit/avplayerviewdelegate/playerviewwillexitfullscreen(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewdelegate/playerviewwillexitfullscreen(_:)
kind: method
module: AVKit
platforms: "macOS 12.0+"
---

# playerViewWillExitFullScreen(_:)

*Instance Method*

Tells the delegate that the player view is about to exit full-screen mode.

**Availability:** macOS 12.0+

```swift
optional func playerViewWillExitFullScreen(_ playerView: AVPlayerView)
```

## Parameters

- `playerView`: The player view.

## See Also

### Responding to full-screen events

- [`playerViewWillEnterFullScreen(_:)`](playerviewwillenterfullscreen(__)~2a5980.md) — Tells the delegate that the player view is about to enter full-screen mode.
- [`playerViewDidEnterFullScreen(_:)`](playerviewdidenterfullscreen(__)~68e677.md) — Tells the delegate that the player view entered full-screen mode.
- [`playerViewDidExitFullScreen(_:)`](playerviewdidexitfullscreen(__)~ee2dea.md) — Tells the delegate that the player view exited full-screen mode.
- [`playerView(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)`](playerview(__restoreuserinterfaceforfullscreenexitwithcompletionhandler_)~3c42d5.md) — Tells the delegate to restore the app’s user interface when exiting full-screen mode.
