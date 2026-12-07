---
title: "mainWindowFrame"
path: /documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration/mainwindowframe
url: https://developer.apple.com/documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration/mainwindowframe
kind: property
module: AVFoundation
platforms: "Mac Catalyst 16.1+, macOS 13.0+"
---

# mainWindowFrame

*Instance Property*

The frame for Desk View after it launches.

**Availability:** Mac Catalyst 16.1+, macOS 13.0+

```swift
var mainWindowFrame: CGRect { get set }
```

## Discussion

The default value is [`zero`](../../../corefoundation/cgrect/zero.md), which tells the system to use the previously set frame. The system uses global screen coordinates to display the frame. When Desk View launches from a native macOS app, the window origin is bottom-left. When it launches from a [Mac Catalyst](../../../uikit/mac-catalyst.md) app, the window origin is top-left.

## See Also

### Customizing the presentation

- [`requiresSetUpModeCompletion`](requiressetupmodecompletion.md) — A Boolean value that specifies whether the system requires the user to complete setup mode before it executes the completion handler.
