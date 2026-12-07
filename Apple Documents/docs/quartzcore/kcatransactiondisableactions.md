---
title: "kCATransactionDisableActions"
path: /documentation/quartzcore/kcatransactiondisableactions
url: https://developer.apple.com/documentation/quartzcore/kcatransactiondisableactions
kind: var
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# kCATransactionDisableActions

*Global Variable*

A key whose value indicates whether implicit actions for property changes made within the transaction group are suppressed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
let kCATransactionDisableActions: String
```

## Discussion

If [`true`](../swift/true.md), implicit actions for property changes made within the transaction group are suppressed.  The value for this key must be an instance of [`NSNumber`](../foundation/nsnumber.md).

## See Also

### Constants

- [`kCATransactionAnimationDuration`](kcatransactionanimationduration.md) — Duration, in seconds, for animations triggered within the transaction group.
- [`kCATransactionAnimationTimingFunction`](kcatransactionanimationtimingfunction.md)
- [`kCATransactionCompletionBlock`](kcatransactioncompletionblock.md)
