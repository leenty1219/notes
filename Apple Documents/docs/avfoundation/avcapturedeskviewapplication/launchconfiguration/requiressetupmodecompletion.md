---
title: "requiresSetUpModeCompletion"
path: /documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration/requiressetupmodecompletion
url: https://developer.apple.com/documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration/requiressetupmodecompletion
kind: property
module: AVFoundation
platforms: "Mac Catalyst 16.1+, macOS 13.0+"
---

# requiresSetUpModeCompletion

*Instance Property*

A Boolean value that specifies whether the system requires the user to complete setup mode before it executes the completion handler.

**Availability:** Mac Catalyst 16.1+, macOS 13.0+

```swift
var requiresSetUpModeCompletion: Bool { get set }
```

## Discussion

The default value is [`false`](../../../swift/false.md), which tells the system to execute the completion handler as soon as it displays Desk View. If [`true`](../../../swift/true.md), the system executes the completion handler after the user completes setup and starts Desk View.

## See Also

### Customizing the presentation

- [`mainWindowFrame`](mainwindowframe.md) — The frame for Desk View after it launches.
