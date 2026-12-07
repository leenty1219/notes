---
title: "seek(to:tolerance:)"
path: /documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy/seek(to:tolerance:)
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacetimecontrollable-50vcy/seek(to:tolerance:)
kind: method
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# seek(to:tolerance:)

*Instance Method*

Requests a seek to the specified position.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor func seek(to position: CMTime, tolerance: CMTime)
```

## Parameters

- `position`: The position to seek to.
- `tolerance`: How close to `position` the actual seek must land. Pass `CMTime.zero` for exact frame-accurate seeking or `CMTime.positiveInfinity` for fast approximate seeking.
