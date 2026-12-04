---
title: "operationID"
path: /documentation/cloudkit/ckoperation/operationid-3eujz
url: https://developer.apple.com/documentation/cloudkit/ckoperation/operationid-3eujz
kind: property
module: CloudKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# operationID

*Instance Property*

A unique identifier for a long-lived operation.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```occ
@property (nonatomic, copy, readonly) CKOperationID operationID;
```

## Discussion

Pass this property’s value to the [`longLivedOperation(for:)`](../ckcontainer/longlivedoperation(for_)~35cf0f.md) method to fetch the corresponding long-lived operation. For more information, see [Long-Lived Operations](../ckoperation.md#Long-Lived-Operations).

## See Also

### Identifying the Operation

- [`CKOperationID`](../ckoperationid.md) — A type that represents the ID of an operation.
