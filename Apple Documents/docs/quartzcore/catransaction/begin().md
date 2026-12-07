---
title: "begin()"
path: /documentation/quartzcore/catransaction/begin()
url: https://developer.apple.com/documentation/quartzcore/catransaction/begin()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# begin()

*Type Method*

Begin a new transaction for the current thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func begin()
```

## Discussion

The transaction is nested within the thread’s current transaction, if there is one.

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Creating and Committing Transactions

- [`commit()`](commit().md) — Commit all changes made during the current transaction.
- [`flush()`](flush().md) — Flushes any extant implicit transaction.
