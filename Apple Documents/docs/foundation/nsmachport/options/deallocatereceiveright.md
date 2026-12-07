---
title: "deallocateReceiveRight"
path: /documentation/foundation/nsmachport/options/deallocatereceiveright
url: https://developer.apple.com/documentation/foundation/nsmachport/options/deallocatereceiveright
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# deallocateReceiveRight

*Type Property*

Remove a receive right when the `NSMachPort` object is invalidated or destroyed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var deallocateReceiveRight: NSMachPort.Options { get }
```

## See Also

### Constants

- [`deallocateSendRight`](deallocatesendright.md) — Deallocate a send right when the `NSMachPort` object is invalidated or destroyed.
