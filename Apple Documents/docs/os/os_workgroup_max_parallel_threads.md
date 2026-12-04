---
title: "os_workgroup_max_parallel_threads"
path: /documentation/os/os_workgroup_max_parallel_threads
url: https://developer.apple.com/documentation/os/os_workgroup_max_parallel_threads
kind: func
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# os_workgroup_max_parallel_threads

*Function*

Returns the maximum number of threads that the system recommends you add to the specified workgroup.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```occ
extern int os_workgroup_max_parallel_threads(os_workgroup_t wg, os_workgroup_mpt_attr_t attr);
```

## Parameters

- `wg`: The workgroup to examine.
- `attr`: Additional attributes. Specify `NULL` for this parameter.

## Discussion

This function returns the theoretical maximum number of threads for a workgroup, which doesn’t take into account the current system load or whether your app has any other workgroups. The actual number of effective threads may be lower.

## See Also

### Workgroup Configuration

- [`os_workgroup_mpt_attr_t`](os_workgroup_mpt_attr_t.md) — An opaque structure containing attributes related to a request for the maximum number of parallel threads.
- [`os_workgroup_set_working_arena`](os_workgroup_set_working_arena.md) — Distributes a block of managed memory to the threads of a workgroup.
- [`os_workgroup_get_working_arena`](os_workgroup_get_working_arena.md) — Retrieves the workgroup’s shared data, and the thread-specific index into that data.
- [`os_workgroup_index`](os_workgroup_index.md) — A unique index that the workgroup assigns to its joined threads.
- [`os_workgroup_working_arena_destructor_t`](os_workgroup_working_arena_destructor_t.md) — A function that deallocates a workgroup’s currently assigned shared memory.
