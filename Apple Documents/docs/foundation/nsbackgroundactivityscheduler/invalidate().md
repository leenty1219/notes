---
title: "invalidate()"
path: /documentation/foundation/nsbackgroundactivityscheduler/invalidate()
url: https://developer.apple.com/documentation/foundation/nsbackgroundactivityscheduler/invalidate()
kind: method
module: Foundation
platforms: "macOS 10.10+"
---

# invalidate()

*Instance Method*

Prevents the background activity from being scheduled again.

**Availability:** macOS 10.10+

```swift
func invalidate()
```

## Discussion

When `invalidate` is used to stop an activity that is currently executing, the activity will still finish executing.

See [Stop Activity](../nsbackgroundactivityscheduler.md#Stop-Activity).
