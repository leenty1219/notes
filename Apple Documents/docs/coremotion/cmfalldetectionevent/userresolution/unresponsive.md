---
title: "CMFallDetectionEvent.UserResolution.unresponsive"
path: /documentation/coremotion/cmfalldetectionevent/userresolution/unresponsive
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionevent/userresolution/unresponsive
kind: case
module: Core Motion
platforms: "watchOS 7.2+"
---

# CMFallDetectionEvent.UserResolution.unresponsive

*Case*

The user didn’t respond to the fall event and the system hasn’t detected recovery motions.

**Availability:** watchOS 7.2+

```swift
case unresponsive
```

## See Also

### Resolutions

- [`CMFallDetectionEvent.UserResolution.confirmed`](confirmed.md) — The user confirmed the event.
- [`CMFallDetectionEvent.UserResolution.dismissed`](dismissed.md) — The user dismissed the fall event alert, but didn’t explicitly confirm or reject the event.
- [`CMFallDetectionEvent.UserResolution.rejected`](rejected.md) — The user rejected the fall event.
