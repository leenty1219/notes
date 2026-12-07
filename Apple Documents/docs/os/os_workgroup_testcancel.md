---
title: "os_workgroup_testcancel"
path: /documentation/os/os_workgroup_testcancel
url: https://developer.apple.com/documentation/os/os_workgroup_testcancel
kind: func
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# os_workgroup_testcancel

*Function*

Returns a Boolean value that indicates whether the workgroup is canceled.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```occ
extern bool os_workgroup_testcancel(os_workgroup_t wg);
```

## Parameters

- `wg`: The workgroup you want to cancel.

## Return Value

`true` if the workgroup is canceled, or `false` if it is still active.

## See Also

### Cancellation

- [`os_workgroup_cancel`](os_workgroup_cancel.md) — Cancels and invalidates the specified workgroup.
