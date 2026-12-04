---
title: "add(_:)"
path: /documentation/cloudkit/ckdatabase/add(_:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/add(_:)
kind: method
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# add(_:)

*Instance Method*

Executes the specified operation in the current database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
func add(_ operation: CKDatabaseOperation)
```

## Parameters

- `operation`: The operation to execute.

## Discussion

Configure the operation fully before you call this method. Prior to the operation executing, CloudKit sets its [`database`](../ckdatabaseoperation/database.md) property to the current database. The operation executes at the priority and quality of service (QoS) that you specify using the [`queuePriority`](../../foundation/operation/queuepriority-swift.property.md) and [`qualityOfService`](../../foundation/operation/qualityofservice.md) properties.
