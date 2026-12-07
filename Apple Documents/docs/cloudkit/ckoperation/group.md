---
title: "group"
path: /documentation/cloudkit/ckoperation/group
url: https://developer.apple.com/documentation/cloudkit/ckoperation/group
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# group

*Instance Property*

The operation’s group.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var group: CKOperationGroup? { get set }
```

## See Also

### Managing the Operation’s Configuration

- [`configuration`](configuration-swift.property.md) — The operation’s configuration.
- [`CKOperation.Configuration`](configuration-swift.class.md) — An object that describes how a CloudKit operation behaves.
- [`longLivedOperationWasPersistedBlock`](longlivedoperationwaspersistedblock.md) — The closure to execute when the server begins to store callbacks for the long-lived operation.
