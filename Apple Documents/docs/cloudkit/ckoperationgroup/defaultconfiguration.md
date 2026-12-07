---
title: "defaultConfiguration"
path: /documentation/cloudkit/ckoperationgroup/defaultconfiguration
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup/defaultconfiguration
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# defaultConfiguration

*Instance Property*

The default configuration for operations in the group.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
@NSCopying var defaultConfiguration: CKOperation.Configuration! { get set }
```

## Discussion

If an operation in the group has its own configuration, that configuration’s values override the default configuration’s values. For more information, see [`CKOperation.Configuration`](../ckoperation/configuration-swift.class.md).

## See Also

### Configuring an Operation Group

- [`expectedReceiveSize`](expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`expectedSendSize`](expectedsendsize.md) — The estimated size of traffic to upload to CloudKit.
- [`name`](name.md) — The operation group’s name.
- [`operationGroupID`](operationgroupid.md) — The operation group’s unique identifier.
- [`quantity`](quantity.md) — The number of operations in the operation group.
- [`CKOperationGroup.TransferSize`](transfersize.md) — Constants that represent possible data transfer sizes.
