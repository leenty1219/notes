---
title: "systemDomainMask"
path: /documentation/foundation/filemanager/searchpathdomainmask/systemdomainmask
url: https://developer.apple.com/documentation/foundation/filemanager/searchpathdomainmask/systemdomainmask
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# systemDomainMask

*Type Property*

A directory for system files provided by Apple (`/System`) .

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var systemDomainMask: FileManager.SearchPathDomainMask { get }
```

## Discussion

This directory can’t be modified.

## See Also

### Specifying Search Path Domains

- [`userDomainMask`](userdomainmask.md) — The user’s home directory—the place to install user’s personal items (`~`).
- [`localDomainMask`](localdomainmask.md) — The place to install items available to everyone on this machine.
- [`networkDomainMask`](networkdomainmask.md) — The place to install items available on the network (`/Network`).
- [`allDomainsMask`](alldomainsmask.md) — All domains.
