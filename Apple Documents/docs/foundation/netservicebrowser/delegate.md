---
title: "delegate"
path: /documentation/foundation/netservicebrowser/delegate
url: https://developer.apple.com/documentation/foundation/netservicebrowser/delegate
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# delegate

*Instance Property*

The delegate object for this instance.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
unowned(unsafe) var delegate: (any NetServiceBrowserDelegate)? { get set }
```

## See Also

### Configuring Network Service Browsers

- [`includesPeerToPeer`](includespeertopeer.md) — Whether to browse over peer-to-peer Bluetooth and Wi-Fi, if available. *(deprecated)*
