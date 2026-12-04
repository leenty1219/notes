---
title: "state"
path: /documentation/localauthentication/laright/state-swift.property
url: https://developer.apple.com/documentation/localauthentication/laright/state-swift.property
kind: property
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# state

*Instance Property*

The current authorization state for a right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var state: LARight.State { get }
```

## See Also

### Monitoring authorization status

- [`checkCanAuthorize(completion:)`](checkcanauthorize(completion_)~1adb71.md) — Checks whether the right has permission to perform authorization.
- [`LARight.State`](state-swift.enum.md) — The possible states for a right during authorization.
