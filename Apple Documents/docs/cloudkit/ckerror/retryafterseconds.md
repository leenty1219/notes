---
title: "retryAfterSeconds"
path: /documentation/cloudkit/ckerror/retryafterseconds
url: https://developer.apple.com/documentation/cloudkit/ckerror/retryafterseconds
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+"
---

# retryAfterSeconds

*Instance Property*

The number of seconds to wait before you retry the request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+

```swift
var retryAfterSeconds: Double? { get }
```

## Discussion

This property’s value is available only when the error’s `code` is [`serviceUnavailable`](serviceunavailable.md) or [`requestRateLimited`](requestratelimited.md).

The error’s `userInfo` dictionary contains the same value as this property. You can access it using the [`CKErrorRetryAfterKey`](../ckerrorretryafterkey.md) key.
