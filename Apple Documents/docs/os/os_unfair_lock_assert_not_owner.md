---
title: "os_unfair_lock_assert_not_owner"
path: /documentation/os/os_unfair_lock_assert_not_owner
url: https://developer.apple.com/documentation/os/os_unfair_lock_assert_not_owner
kind: func
module: os
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# os_unfair_lock_assert_not_owner

*Function*

Triggers an assertion if the calling thread owns the specified unfair lock.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
extern void os_unfair_lock_assert_not_owner(const os_unfair_lock *lock);
```

## Parameters

- `lock`: A pointer to the unfair lock to check.

## Discussion

If the lock is unlocked or owned by a thread other than the calling thread, this function returns normally. If the lock is currently owned by the calling thread, this function asserts and terminates the process.

## See Also

### Unfair Locking

- [`os_unfair_lock`](os_unfair_lock.md) — A structure that contains the data for an unfair lock.
- [`OS_UNFAIR_LOCK_INIT`](os_unfair_lock_init.md) — A value you use to initialize a new unfair lock.
- [`os_unfair_lock_t`](os_unfair_lock_t.md) — A pointer to an unfair lock structure.
- [`os_unfair_lock_lock`](os_unfair_lock_lock.md) — Performs a low-level lock that acquires a passed-in lock, and blocks if another thread currently holds that lock.
- [`os_unfair_lock_lock_with_flags`](os_unfair_lock_lock_with_flags.md) — Performs a low-level lock that acquires a passed-in lock, blocks if another thread currently holds that lock, and applies optional behavior flags.
- [`os_unfair_lock_flags_t`](os_unfair_lock_flags_t.md) — Flags that affect the behavior of an unfair locking operation.
- [`os_unfair_lock_trylock`](os_unfair_lock_trylock.md) — Locks an unfair lock if it is not already locked.
- [`os_unfair_lock_unlock`](os_unfair_lock_unlock.md) — Unlocks an unfair lock.
- [`os_unfair_lock_assert_owner`](os_unfair_lock_assert_owner.md) — Triggers an assertion if the calling thread doesn’t own the specified unfair lock.
- [`os_unfair_lock_flags_t`](os_unfair_lock_flags_t.md) — Flags that affect the behavior of an unfair locking operation.
