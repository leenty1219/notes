---
title: "resolution"
path: /documentation/coremotion/cmfalldetectionevent/resolution
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionevent/resolution
kind: property
module: Core Motion
platforms: "watchOS 7.2+"
---

# resolution

*Instance Property*

The event’s resolution.

**Availability:** watchOS 7.2+

```swift
var resolution: CMFallDetectionEvent.UserResolution { get }
```

## Discussion

The resolution of an event reflects the user’s action in response to the fall detection notification. For example, the user might tap a button to respond inside the notification, or press the digital crown to dismiss the notification.

## See Also

### Accessing Fall Data

- [`CMFallDetectionEvent.UserResolution`](userresolution.md) — User resolutions for fall detection events.
