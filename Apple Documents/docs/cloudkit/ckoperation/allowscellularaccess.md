---
title: "allowsCellularAccess"
path: /documentation/cloudkit/ckoperation/allowscellularaccess
url: https://developer.apple.com/documentation/cloudkit/ckoperation/allowscellularaccess
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# allowsCellularAccess

*Instance Property*

A Boolean value that indicates whether the operation can send data over the cellular network.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
var allowsCellularAccess: Bool { get set }
```

## Discussion

When you send or receive many records, or when you send records with large assets, you might set this property to [`false`](../../swift/false.md) to avoid consuming too much of the user’s cellular data bandwidth. The default value is [`true`](../../swift/true.md).

When this property is [`false`](../../swift/false.md), the operation fails if Wi-Fi isn’t available.

## See Also

### Deprecated Properties

- [`container`](container.md) — The operation’s container. *(deprecated)*
- [`isLongLived`](islonglived.md) — A Boolean value that indicates whether the operation is long-lived. *(deprecated)*
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The timeout interval when waiting for additional data. *(deprecated)*
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request can use. *(deprecated)*
