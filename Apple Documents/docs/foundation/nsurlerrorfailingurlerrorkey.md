---
title: "NSURLErrorFailingURLErrorKey"
path: /documentation/foundation/nsurlerrorfailingurlerrorkey
url: https://developer.apple.com/documentation/foundation/nsurlerrorfailingurlerrorkey
kind: var
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLErrorFailingURLErrorKey

*Global Variable*

The URL which caused a load to fail.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSURLErrorFailingURLErrorKey: String
```

## Discussion

The corresponding value is an [`NSURL`](nsurl.md) instance.

## See Also

### Keys

- [`NSURLErrorFailingURLPeerTrustErrorKey`](nsurlerrorfailingurlpeertrusterrorkey.md) — The state of a failed SSL handshake.
- [`NSURLErrorFailingURLStringErrorKey`](nsurlerrorfailingurlstringerrorkey.md) — The URL which caused a load to fail. *(deprecated)*
- [`NSURLErrorBackgroundTaskCancelledReasonKey`](nsurlerrorbackgroundtaskcancelledreasonkey.md) — A key in the error dictionary that provides the reason for canceling a background task.
- [URL Session Background Task Cancellation Reasons](url-session-background-task-cancellation-reasons.md) — Reasons that indicate why the system canceled a background task.
- [`NSURLErrorNetworkUnavailableReasonKey`](nsurlerrornetworkunavailablereasonkey.md) — The reason the network was unavailable for a task.
- [`URLError.NetworkUnavailableReason`](urlerror/networkunavailablereason-swift.enum.md) — An enumeration of reasons explaining why a task couldn’t satisfy networking constraints.
