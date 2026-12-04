---
title: "timedOut"
path: /documentation/avfoundation/avcontentkeyrequest/retryreason/timedout
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/retryreason/timedout
kind: property
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# timedOut

*Type Property*

A key response that wasn’t set soon enough.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
static let timedOut: AVContentKeyRequest.RetryReason
```

## Discussion

The response timed out because the initial request or response (or both) took too long, or because the lease expired during the request.

## See Also

### Reasons for content key request retry

- [`receivedObsoleteContentKey`](receivedobsoletecontentkey.md) — An obsolete key response that was set on the previous content key request.
- [`receivedResponseWithExpiredLease`](receivedresponsewithexpiredlease.md) — A key response with an expired lease that was set on the previous content key request.
