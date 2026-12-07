---
title: "qualityOfService"
path: /documentation/cloudkit/ckoperation/configuration-swift.class/qualityofservice
url: https://developer.apple.com/documentation/cloudkit/ckoperation/configuration-swift.class/qualityofservice
kind: property
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# qualityOfService

*Instance Property*

The priority that the system uses when it allocates resources to the operations that use this configuration.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var qualityOfService: QualityOfService { get set }
```

## See Also

### Preparing a Configuration

- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that indicates whether operations that use this configuration can send data over the cellular network.
- [`container`](container.md) — The configuration’s container.
- [`isLongLived`](islonglived.md) — A Boolean value that indicates whether the operations that use this configuration are long-lived.
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The maximum amount of time that a request can take.
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request can take.
