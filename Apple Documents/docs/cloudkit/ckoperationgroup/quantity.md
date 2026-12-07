---
title: "quantity"
path: /documentation/cloudkit/ckoperationgroup/quantity
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup/quantity
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# quantity

*Instance Property*

The number of operations in the operation group.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var quantity: Int { get set }
```

## Discussion

This property shows the number of operations that you expect to be in this operation group. It’s the developer’s responsibility to set this value.

## See Also

### Configuring an Operation Group

- [`defaultConfiguration`](defaultconfiguration.md) — The default configuration for operations in the group.
- [`expectedReceiveSize`](expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`expectedSendSize`](expectedsendsize.md) — The estimated size of traffic to upload to CloudKit.
- [`name`](name.md) — The operation group’s name.
- [`operationGroupID`](operationgroupid.md) — The operation group’s unique identifier.
- [`CKOperationGroup.TransferSize`](transfersize.md) — Constants that represent possible data transfer sizes.
