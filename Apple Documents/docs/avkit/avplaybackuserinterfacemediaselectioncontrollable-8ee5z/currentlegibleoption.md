---
title: "currentLegibleOption"
path: /documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentlegibleoption
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemediaselectioncontrollable-8ee5z/currentlegibleoption
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# currentLegibleOption

*Instance Property*

The currently selected subtitle or caption track.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor var currentLegibleOption: AVPlaybackUserInterfaceMediaSelectionOption? { get set }
```

## Discussion

Should be one of the options in [`legibleOptions`](legibleoptions.md).
