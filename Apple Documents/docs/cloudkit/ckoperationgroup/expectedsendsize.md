---
title: "expectedSendSize"
path: /documentation/cloudkit/ckoperationgroup/expectedsendsize
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup/expectedsendsize
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# expectedSendSize

*Instance Property*

The estimated size of traffic to upload to CloudKit.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var expectedSendSize: CKOperationGroup.TransferSize { get set }
```

## Discussion

This property informs the system about the amount of data your app can transfer. An order-of-magnitude estimate is better than no estimate, and accuracy helps performance. The system checks this value when it schedules discretionary network requests.

## See Also

### Configuring an Operation Group

- [`defaultConfiguration`](defaultconfiguration.md) — The default configuration for operations in the group.
- [`expectedReceiveSize`](expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`name`](name.md) — The operation group’s name.
- [`operationGroupID`](operationgroupid.md) — The operation group’s unique identifier.
- [`quantity`](quantity.md) — The number of operations in the operation group.
- [`CKOperationGroup.TransferSize`](transfersize.md) — Constants that represent possible data transfer sizes.
