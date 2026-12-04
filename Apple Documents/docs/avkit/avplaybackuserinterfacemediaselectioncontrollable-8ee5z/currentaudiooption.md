---
title: "currentAudioOption"
path: /documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentaudiooption
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentaudiooption
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# currentAudioOption

*Instance Property*

The currently selected audio track.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor var currentAudioOption: AVPlaybackUserInterfaceMediaSelectionOption? { get set }
```

## Discussion

Should be one of the options in [`audioOptions`](audiooptions.md).
