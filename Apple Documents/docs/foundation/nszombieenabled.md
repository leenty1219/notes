---
title: "NSZombieEnabled"
path: /documentation/foundation/nszombieenabled
url: https://developer.apple.com/documentation/foundation/nszombieenabled
kind: var
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSZombieEnabled

*Global Variable*

A global variable related to zombie objects that in practice has no effect.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
extern BOOL NSZombieEnabled;
```

## See Also

### Diagnostics and Debugging

- [`NSLog`](nslog.md) — Logs an error message to the Apple System Log facility.
- [`NSLogv(_:_:)`](nslogv(____)~737f38.md) — Logs an error message to the Apple System Log facility.
- [`NSDeallocateZombies`](nsdeallocatezombies.md) — A global variable that determines whether or not the memory of zombie objects is deallocated.
- [`NSDebugEnabled`](nsdebugenabled.md) — A global variable that can be used to enable debug behavior in your app, such as extra logging.
- [`NSKeepAllocationStatistics`](nskeepallocationstatistics.md) — A no-longer-used global variable related to keeping statistics.
