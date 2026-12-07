---
title: "kCATransactionAnimationDuration"
path: /documentation/quartzcore/kcatransactionanimationduration
url: https://developer.apple.com/documentation/quartzcore/kcatransactionanimationduration
kind: var
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# kCATransactionAnimationDuration

*Global Variable*

Duration, in seconds, for animations triggered within the transaction group.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
let kCATransactionAnimationDuration: String
```

## Discussion

The value for this key must be an instance of [`NSNumber`](../foundation/nsnumber.md).

## See Also

### Constants

- [`kCATransactionDisableActions`](kcatransactiondisableactions.md) — A key whose value indicates whether implicit actions for property changes made within the transaction group are suppressed.
- [`kCATransactionAnimationTimingFunction`](kcatransactionanimationtimingfunction.md)
- [`kCATransactionCompletionBlock`](kcatransactioncompletionblock.md)
