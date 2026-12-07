---
title: "suspensionReasonsDidChangeNotification"
path: /documentation/avfoundation/avplaybackcoordinator/suspensionreasonsdidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/suspensionreasonsdidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# suspensionReasonsDidChangeNotification

*Type Property*

A notification that the coordinator posts when its suspension reasons change.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class let suspensionReasonsDidChangeNotification: NSNotification.Name
```

## See Also

### Observing suspension reasons

- [`suspensionReasons`](suspensionreasons.md) — The reasons a coordinator is currently unable to participate in a group playback activity.
