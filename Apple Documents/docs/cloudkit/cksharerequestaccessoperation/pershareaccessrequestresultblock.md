---
title: "perShareAccessRequestResultBlock"
path: /documentation/cloudkit/cksharerequestaccessoperation/pershareaccessrequestresultblock
url: https://developer.apple.com/documentation/cloudkit/cksharerequestaccessoperation/pershareaccessrequestresultblock
kind: property
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# perShareAccessRequestResultBlock

*Instance Property*

The closure to execute when CloudKit processes a share access request.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var perShareAccessRequestResultBlock: ((URL, Result<Void, any Error>) -> Void)? { get set }
```

## Discussion

This property is a closure that returns no value and has the following parameters:

- The URL of the processed share.
- A [`Result`](../../swift/result.md) that contains either

  - A successful `Result`
  - An error that provides information about a failure processing the share access request.

The closure executes once for each URL in the [`shareURLs`](shareurls.md) property. Each time the closure executes, it executes serially with respect to the other closure of the operation.

If you intend to use this closure to process results, set it before you execute the operation or submit the operation to a queue.
