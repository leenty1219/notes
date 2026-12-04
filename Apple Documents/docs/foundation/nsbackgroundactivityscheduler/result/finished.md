---
title: "NSBackgroundActivityScheduler.Result.finished"
path: /documentation/foundation/nsbackgroundactivityscheduler/result/finished
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/result/finished
kind: case
module: Foundation
platforms: "macOS 10.10+"
---

# NSBackgroundActivityScheduler.Result.finished

*Case*

The activity has finished executing. If the activity repeats, the next invocation is scheduled by the system.

**Availability:** macOS 10.10+

```swift
case finished
```

## See Also

### Constants

- [`NSBackgroundActivityScheduler.Result.deferred`](deferred.md) — System conditions have changed since the time the activity began executing, and deferral of additional work is recommended.
