---
title: "kCATransactionAnimationTimingFunction"
path: /documentation/quartzcore/kcatransactionanimationtimingfunction
url: https://developer.apple.com/documentation/quartzcore/kcatransactionanimationtimingfunction
kind: var
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# kCATransactionAnimationTimingFunction

*Global Variable*

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
let kCATransactionAnimationTimingFunction: String
```

## Discussion

An instance of [`CAMediaTimingFunction`](camediatimingfunction.md) that overrides the timing function for all animations triggered within the transaction group.

## See Also

### Constants

- [`kCATransactionAnimationDuration`](kcatransactionanimationduration.md) — Duration, in seconds, for animations triggered within the transaction group.
- [`kCATransactionDisableActions`](kcatransactiondisableactions.md) — A key whose value indicates whether implicit actions for property changes made within the transaction group are suppressed.
- [`kCATransactionCompletionBlock`](kcatransactioncompletionblock.md)
