---
title: "os_workgroup_parallel_t"
path: /documentation/os/os_workgroup_parallel_t
url: https://developer.apple.com/documentation/os/os_workgroup_parallel_t
kind: typealias
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# os_workgroup_parallel_t

*Type Alias*

A workgroup object that supports the scheduling of threads that work in parallel to complete a task.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef OS_os_workgroup<OS_os_workgroup_parallel> * os_workgroup_parallel_t;
```

## See Also

### Parallel

- [`os_workgroup_parallel_create`](os_workgroup_parallel_create.md) — Creates a new workgroup that manges threads working on a single task in parallel.
