---
title: "timeoutIntervalForRequest"
path: /documentation/cloudkit/ckoperation/timeoutintervalforrequest
url: https://developer.apple.com/documentation/cloudkit/ckoperation/timeoutintervalforrequest
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# timeoutIntervalForRequest

*Instance Property*

The timeout interval when waiting for additional data.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
var timeoutIntervalForRequest: TimeInterval { get set }
```

## Discussion

This property determines the request timeout interval for the operation, which controls how long, in seconds, the operation waits for additional data to arrive before stopping. The timer for this value resets whenever new data arrives. When the timer reaches the interval without receiving any new data, it triggers a timeout.

The default value is `60`.

## See Also

### Deprecated Properties

- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the operation can send data over the cellular network. *(deprecated)*
- [`container`](container.md) — The operation’s container. *(deprecated)*
- [`isLongLived`](islonglived.md) — A Boolean value that indicates whether the operation is long-lived. *(deprecated)*
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request can use. *(deprecated)*
