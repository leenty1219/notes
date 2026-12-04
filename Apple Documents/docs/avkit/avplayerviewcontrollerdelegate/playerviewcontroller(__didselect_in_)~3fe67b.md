---
title: "playerViewController(_:didSelect:in:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didselect:in:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didselect:in:)
kind: method
module: AVKit
platforms: "tvOS 9.0+"
---

# playerViewController(_:didSelect:in:)

*Instance Method*

Tells the delegate when the user selects a media option from a media selection group.

**Availability:** tvOS 9.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, didSelect mediaSelectionOption: AVMediaSelectionOption?, in mediaSelectionGroup: AVMediaSelectionGroup)
```

## Parameters

- `playerViewController`: The player view controller.
- `mediaSelectionOption`: The user’s selected media option, which may be `nil`.
- `mediaSelectionGroup`: The media selection group in which the selected media option exists.
