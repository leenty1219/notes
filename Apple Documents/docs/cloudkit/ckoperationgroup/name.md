---
title: "name"
path: /documentation/cloudkit/ckoperationgroup/name
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup/name
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# name

*Instance Property*

The operation group’s name.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var name: String? { get set }
```

## Discussion

The system sends the name of the operation group to CloudKit to provide aggregate reporting for [`CKOperationGroup`](../ckoperationgroup.md). The name must not include any personal data.

## See Also

### Configuring an Operation Group

- [`defaultConfiguration`](defaultconfiguration.md) — The default configuration for operations in the group.
- [`expectedReceiveSize`](expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`expectedSendSize`](expectedsendsize.md) — The estimated size of traffic to upload to CloudKit.
- [`operationGroupID`](operationgroupid.md) — The operation group’s unique identifier.
- [`quantity`](quantity.md) — The number of operations in the operation group.
- [`CKOperationGroup.TransferSize`](transfersize.md) — Constants that represent possible data transfer sizes.
