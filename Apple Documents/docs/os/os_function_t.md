---
title: "os_function_t"
path: /documentation/os/os_function_t
url: https://developer.apple.com/documentation/os/os_function_t
kind: typealias
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# os_function_t

*Type Alias*

A pointer to a function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
typedef void (*)(void *) os_function_t;
```

## See Also

### Memory

- [`os_proc_available_memory`](os_proc_available_memory.md) — Determines the amount of memory available to the current app.
- [`os_block_t`](os_block_t.md) — A block that takes no arguments and returns no value.
- [`os_release`](os_release-c.func.md)
- [`os_retain`](os_retain-c.func.md)
