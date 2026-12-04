---
title: "OS_UNFAIR_LOCK_INIT"
path: /documentation/os/os_unfair_lock_init
url: https://developer.apple.com/documentation/os/os_unfair_lock_init
kind: macro
module: os
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# OS_UNFAIR_LOCK_INIT

*Macro*

A value you use to initialize a new unfair lock.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define OS_UNFAIR_LOCK_INIT
```

## See Also

### Unfair Locking

- [`os_unfair_lock`](os_unfair_lock.md) — A structure that contains the data for an unfair lock.
- [`os_unfair_lock_t`](os_unfair_lock_t.md) — A pointer to an unfair lock structure.
- [`os_unfair_lock_lock`](os_unfair_lock_lock.md) — Performs a low-level lock that acquires a passed-in lock, and blocks if another thread currently holds that lock.
- [`os_unfair_lock_lock_with_flags`](os_unfair_lock_lock_with_flags.md) — Performs a low-level lock that acquires a passed-in lock, blocks if another thread currently holds that lock, and applies optional behavior flags.
- [`os_unfair_lock_flags_t`](os_unfair_lock_flags_t.md) — Flags that affect the behavior of an unfair locking operation.
- [`os_unfair_lock_trylock`](os_unfair_lock_trylock.md) — Locks an unfair lock if it is not already locked.
- [`os_unfair_lock_unlock`](os_unfair_lock_unlock.md) — Unlocks an unfair lock.
- [`os_unfair_lock_assert_owner`](os_unfair_lock_assert_owner.md) — Triggers an assertion if the calling thread doesn’t own the specified unfair lock.
- [`os_unfair_lock_assert_not_owner`](os_unfair_lock_assert_not_owner.md) — Triggers an assertion if the calling thread owns the specified unfair lock.
- [`os_unfair_lock_flags_t`](os_unfair_lock_flags_t.md) — Flags that affect the behavior of an unfair locking operation.
