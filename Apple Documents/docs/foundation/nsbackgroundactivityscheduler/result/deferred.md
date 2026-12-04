---
title: "NSBackgroundActivityScheduler.Result.deferred"
path: /documentation/foundation/nsbackgroundactivityscheduler/result/deferred
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/result/deferred
kind: case
module: Foundation
platforms: "macOS 10.10+"
---

# NSBackgroundActivityScheduler.Result.deferred

*Case*

System conditions have changed since the time the activity began executing, and deferral of additional work is recommended.

**Availability:** macOS 10.10+

```swift
case deferred
```

## See Also

### Constants

- [`NSBackgroundActivityScheduler.Result.finished`](finished.md) — The activity has finished executing. If the activity repeats, the next invocation is scheduled by the system.
