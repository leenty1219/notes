---
title: "networkDomainMask"
path: /documentation/foundation/filemanager/searchpathdomainmask/networkdomainmask
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdomainmask/networkdomainmask
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# networkDomainMask

*Type Property*

The place to install items available on the network (`/Network`).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var networkDomainMask: FileManager.SearchPathDomainMask { get }
```

## See Also

### Specifying Search Path Domains

- [`userDomainMask`](userdomainmask.md) — The user’s home directory—the place to install user’s personal items (`~`).
- [`localDomainMask`](localdomainmask.md) — The place to install items available to everyone on this machine.
- [`systemDomainMask`](systemdomainmask.md) — A directory for system files provided by Apple (`/System`) .
- [`allDomainsMask`](alldomainsmask.md) — All domains.
