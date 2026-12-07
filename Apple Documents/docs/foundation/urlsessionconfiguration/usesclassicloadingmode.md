---
title: "usesClassicLoadingMode"
path: /documentation/foundation/urlsessionconfiguration/usesclassicloadingmode
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/usesclassicloadingmode
kind: property
module: Foundation
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# usesClassicLoadingMode

*Instance Property*

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
var usesClassicLoadingMode: Bool { get set }
```

## See Also

### Setting general properties

- [`identifier`](identifier.md) — The background session identifier of the configuration object.
- [`httpAdditionalHeaders`](httpadditionalheaders.md) — A dictionary of additional headers to send with requests.
- [`networkServiceType`](networkservicetype.md) — The type of network service for all tasks within network sessions to enable Cellular Network Slicing.
- [`allowsCellularAccess`](allowscellularaccess.md) — A Boolean value that determines whether connections should be made over a cellular network.
- [`timeoutIntervalForRequest`](timeoutintervalforrequest.md) — The timeout interval to use when waiting for additional data.
- [`timeoutIntervalForResource`](timeoutintervalforresource.md) — The maximum amount of time that a resource request should be allowed to take.
- [`sharedContainerIdentifier`](sharedcontaineridentifier.md) — The identifier for the shared container into which files in background URL sessions should be downloaded.
- [`waitsForConnectivity`](waitsforconnectivity.md) — A Boolean value that indicates whether the session should wait for connectivity to become available, or fail immediately.
