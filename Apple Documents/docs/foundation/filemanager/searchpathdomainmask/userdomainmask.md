---
title: "userDomainMask"
path: /documentation/foundation/filemanager/searchpathdomainmask/userdomainmask
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdomainmask/userdomainmask
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userDomainMask

*Type Property*

The user’s home directory—the place to install user’s personal items (`~`).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var userDomainMask: FileManager.SearchPathDomainMask { get }
```

## See Also

### Specifying Search Path Domains

- [`localDomainMask`](localdomainmask.md) — The place to install items available to everyone on this machine.
- [`networkDomainMask`](networkdomainmask.md) — The place to install items available on the network (`/Network`).
- [`systemDomainMask`](systemdomainmask.md) — A directory for system files provided by Apple (`/System`) .
- [`allDomainsMask`](alldomainsmask.md) — All domains.
