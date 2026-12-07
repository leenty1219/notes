---
title: "timeoutIntervalForResource"
path: /documentation/cloudkit/ckoperation/timeoutintervalforresource
url: https://developer.apple.com/documentation/cloudkit/ckoperation/timeoutintervalforresource
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# timeoutIntervalForResource

*Instance Property*

The maximum amount of time that a resource request can use.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 10.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
var timeoutIntervalForResource: TimeInterval { get set }
```

## Discussion

This property determines the resource timeout interval for this operation, which controls how long, in seconds, to wait for the entire operation to complete before stopping. The resource timer starts when the operation executes and counts until either the operation completes or this timeout interval occurs, whichever comes first.

The default value is `604800`, the number of seconds in 7 days.

## See Also

### Deprecated Properties

- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the operation can send data over the cellular network. *(deprecated)*
- [`container`](container.md) — The operation’s container. *(deprecated)*
- [`isLongLived`](islonglived.md) — A Boolean value that indicates whether the operation is long-lived. *(deprecated)*
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The timeout interval when waiting for additional data. *(deprecated)*
