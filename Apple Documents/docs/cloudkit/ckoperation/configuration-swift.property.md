---
title: "configuration"
path: /documentation/cloudkit/ckoperation/configuration-swift.property
url: https://developer.apple.com/documentation/cloudkit/ckoperation/configuration-swift.property
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# configuration

*Instance Property*

The operation’s configuration.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
@NSCopying var configuration: CKOperation.Configuration! { get set }
```

## See Also

### Managing the Operation’s Configuration

- [`CKOperation.Configuration`](configuration-swift.class.md) — An object that describes how a CloudKit operation behaves.
- [`group`](group.md) — The operation’s group.
- [`longLivedOperationWasPersistedBlock`](longlivedoperationwaspersistedblock.md) — The closure to execute when the server begins to store callbacks for the long-lived operation.
