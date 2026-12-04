---
title: "CKOperationGroup.TransferSize"
path: /documentation/cloudkit/ckoperationgroup/transfersize
url: https://developer.apple.com/documentation/cloudkit/ckoperationgroup/transfersize
kind: enum
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# CKOperationGroup.TransferSize

*Enumeration*

Constants that represent possible data transfer sizes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum TransferSize
```

## Topics

### Transfer Sizes

- [`CKOperationGroup.TransferSize.kilobytes`](transfersize/kilobytes.md) — A transfer size that represents 1 or more kilobytes.
- [`CKOperationGroup.TransferSize.megabytes`](transfersize/megabytes.md) — A transfer size that represents 1 or more megabytes.
- [`CKOperationGroup.TransferSize.gigabytes`](transfersize/gigabytes.md) — A transfer size that represents 1 or more gigabytes.
- [`CKOperationGroup.TransferSize.tensOfMegabytes`](transfersize/tensofmegabytes.md) — A transfer size that represents tens of megabytes.
- [`CKOperationGroup.TransferSize.tensOfGigabytes`](transfersize/tensofgigabytes.md) — A transfer size that represents tens of gigabytes.
- [`CKOperationGroup.TransferSize.hundredsOfMegabytes`](transfersize/hundredsofmegabytes.md) — A transfer size that represents hundreds of megabytes.
- [`CKOperationGroup.TransferSize.hundredsOfGigabytes`](transfersize/hundredsofgigabytes.md) — A transfer size that represents hundreds of gigabytes.
- [`CKOperationGroup.TransferSize.unknown`](transfersize/unknown.md) — An unknown transfer size.

### Initializers

- [`init(rawValue:)`](transfersize/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring an Operation Group

- [`defaultConfiguration`](defaultconfiguration.md) — The default configuration for operations in the group.
- [`expectedReceiveSize`](expectedreceivesize.md) — The estimated size of traffic to download from CloudKit.
- [`expectedSendSize`](expectedsendsize.md) — The estimated size of traffic to upload to CloudKit.
- [`name`](name.md) — The operation group’s name.
- [`operationGroupID`](operationgroupid.md) — The operation group’s unique identifier.
- [`quantity`](quantity.md) — The number of operations in the operation group.
