---
title: "container"
path: /documentation/cloudkit/ckoperation/container
url: https://developer.apple.com/documentation/cloudkit/ckoperation/container
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# container

*Instance Property*

The operation’s container.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
var container: CKContainer? { get set }
```

## Discussion

The container defines where the operation executes. The [`add(_:)`](../ckcontainer/add(__)~29d7c7.md) method of the [`CKContainer`](../ckcontainer.md) and [`CKDatabase`](../ckdatabase.md) classes implicitly set this property to their container.

If you execute the operation yourself, either directly or using a custom operation queue, set the value of this property explicitly. If the value is `nil` when you execute an operation, the operation implicitly executes in your app’s default container.

## See Also

### Deprecated Properties

- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether the operation can send data over the cellular network. *(deprecated)*
- [`isLongLived`](islonglived.md) — A Boolean value that indicates whether the operation is long-lived. *(deprecated)*
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The timeout interval when waiting for additional data. *(deprecated)*
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request can use. *(deprecated)*
