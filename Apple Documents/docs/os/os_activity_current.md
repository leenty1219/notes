---
title: "OS_ACTIVITY_CURRENT"
path: /documentation/os/os_activity_current
url: https://developer.apple.com/documentation/os/os_activity_current
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_ACTIVITY_CURRENT

*Macro*

A special value that selects the current activity, if there is one.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define OS_ACTIVITY_CURRENT
```

## Discussion

When creating a new activity, pass this value as the activity’s parent to create the new activity with the current activity as its parent. If there is no active activity, the creation function returns the new activity as a top-level activity without a parent.

## See Also

### Choosing a Special Activity

- [`OS_ACTIVITY_NONE`](os_activity_none.md) — A special value that indicates a nonexistent activity.
