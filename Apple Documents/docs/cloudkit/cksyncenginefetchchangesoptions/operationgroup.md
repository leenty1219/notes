---
title: "operationGroup"
path: /documentation/cloudkit/cksyncenginefetchchangesoptions/operationgroup
url: https://developer.apple.com/documentation/cloudkit/cksyncenginefetchchangesoptions/operationgroup
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# operationGroup

*Instance Property*

The operation group to use for the underlying CloudKit operations.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (strong) CKOperationGroup * operationGroup;
```

## Discussion

> **Tip**
>
> Providing a specific operation group helps you to identify and analyze the telemetry of fetch operations in CloudKit Console.

The default value is `nil`.
