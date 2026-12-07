---
title: "acceptSharesResultBlock"
path: /documentation/cloudkit/ckacceptsharesoperation/acceptsharesresultblock
url: https://developer.apple.com/documentation/cloudkit/ckacceptsharesoperation/acceptsharesresultblock
kind: property
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# acceptSharesResultBlock

*Instance Property*

The closure to execute when the operation finishes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
var acceptSharesResultBlock: ((Result<Void, any Error>) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameter:

- A [`Result`](../../swift/result.md) that contains either:

  - A successful `Result`, or
  - An error that contains information about a problem encountered processing the shares.

This closure executes only once. The closure executes serially with respect to the other closures of the operation.

Set this property’s value before you execute the operation or submit it to a queue.
