---
title: "isLongLived"
path: /documentation/cloudkit/ckoperation/islonglived
url: https://developer.apple.com/documentation/cloudkit/ckoperation/islonglived
kind: property
module: CloudKit
platforms: "iOS 9.3+ (deprecated 11.0), iPadOS 9.3+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 9.2+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# isLongLived

*Instance Property*

A Boolean value that indicates whether the operation is long-lived.

**Availability:** iOS 9.3+ (deprecated 11.0), iPadOS 9.3+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.13), tvOS 9.2+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
var isLongLived: Bool { get set }
```

## Discussion

Set this property to [`true`](../../swift/true.md) to make the operation long-lived. The default value is [`false`](../../swift/false.md). If you change this property’s value after you execute the operation, the change has no effect.

For more information, see [Long-Lived Operations](../ckoperation.md#Long-Lived-Operations).

## See Also

### Deprecated Properties

- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the operation can send data over the cellular network. *(deprecated)*
- [`container`](container.md) — The operation’s container. *(deprecated)*
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The timeout interval when waiting for additional data. *(deprecated)*
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request can use. *(deprecated)*
