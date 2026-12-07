---
title: "commit()"
path: /documentation/quartzcore/catransaction/commit()
url: https://developer.apple.com/documentation/quartzcore/catransaction/commit()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# commit()

*Type Method*

Commit all changes made during the current transaction.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class func commit()
```

## Discussion

Raises an exception if no current transaction exists.

## See Also

### Creating and Committing Transactions

- [`begin()`](begin().md) — Begin a new transaction for the current thread.
- [`flush()`](flush().md) — Flushes any extant implicit transaction.
