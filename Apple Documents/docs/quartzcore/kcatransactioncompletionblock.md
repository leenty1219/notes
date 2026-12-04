---
title: "kCATransactionCompletionBlock"
path: /documentation/quartzcore/kcatransactioncompletionblock
url: https://developer.apple.com/documentation/quartzcore/kcatransactioncompletionblock
kind: var
module: Core Animation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# kCATransactionCompletionBlock

*Global Variable*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
let kCATransactionCompletionBlock: String
```

## Discussion

A completion block object that is guaranteed to be called (on the main thread) as soon as all animations subsequently added by this transaction group have completed (or have been removed.) If no animations are added before the current transaction group is committed (or the completion block is set to a different value,) the block will be invoked immediately.

## See Also

### Constants

- [`kCATransactionAnimationDuration`](kcatransactionanimationduration.md) — Duration, in seconds, for animations triggered within the transaction group.
- [`kCATransactionDisableActions`](kcatransactiondisableactions.md) — A key whose value indicates whether implicit actions for property changes made within the transaction group are suppressed.
- [`kCATransactionAnimationTimingFunction`](kcatransactionanimationtimingfunction.md)
