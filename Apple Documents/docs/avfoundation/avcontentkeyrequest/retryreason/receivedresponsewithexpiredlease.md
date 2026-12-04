---
title: "receivedResponseWithExpiredLease"
path: /documentation/avfoundation/avcontentkeyrequest/retryreason/receivedresponsewithexpiredlease
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/retryreason/receivedresponsewithexpiredlease
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# receivedResponseWithExpiredLease

*Type Property*

A key response with an expired lease that was set on the previous content key request.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
static let receivedResponseWithExpiredLease: AVContentKeyRequest.RetryReason
```

## See Also

### Reasons for content key request retry

- [`receivedObsoleteContentKey`](receivedobsoletecontentkey.md) — An obsolete key response that was set on the previous content key request.
- [`timedOut`](timedout.md) — A key response that wasn’t set soon enough.
