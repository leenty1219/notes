---
title: "operationID"
path: /documentation/cloudkit/ckoperation/operationid-8auuc
url: https://developer.apple.com/documentation/cloudkit/ckoperation/operationid-8auuc
kind: property
module: CloudKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS, watchOS 3.0+, Swift 4.2+"
---

# operationID

*Instance Property*

A unique identifier for a long-lived operation.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS, watchOS 3.0+, Swift 4.2+

```swift
var operationID: CKOperation.ID { get }
```

## Discussion

Pass this property’s value to the [`longLivedOperation(for:)`](../ckcontainer/longlivedoperation(for_)~35cf0f.md) method to fetch the corresponding long-lived operation. For more information, see [Long-Lived Operations](../ckoperation.md#Long-Lived-Operations).

## See Also

### Identifying the Operation

- [`CKOperation.ID`](id.md) — A type that represents the ID of an operation.
