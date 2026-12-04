---
title: "NSXPCConnectionErrorMinimum"
path: /documentation/foundation/nsxpcconnectionerrorminimum-swift.var
url: https://developer.apple.com/documentation/foundation/nsxpcconnectionerrorminimum-swift.var
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCConnectionErrorMinimum

*Global Variable*

The lower bounds of XPC connection error code values.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSXPCConnectionErrorMinimum: Int { get }
```

## Discussion

All XPC error codes have values between [`NSXPCConnectionErrorMinimum`](nsxpcconnectionerrorminimum-swift.var.md) and [`NSXPCConnectionErrorMaximum`](nsxpcconnectionerrormaximum-swift.var.md), exclusive. This constant does not correspond to any particular error.

## See Also

### Error codes

- [`NSXPCConnectionInterrupted`](nsxpcconnectioninterrupted-swift.var.md) — The XPC connection was interrupted.
- [`NSXPCConnectionInvalid`](nsxpcconnectioninvalid-swift.var.md) — The XPC connection was invalid.
- [`NSXPCConnectionReplyInvalid`](nsxpcconnectionreplyinvalid-swift.var.md) — The XPC connection reply was invalid.
- [`NSXPCConnectionErrorMaximum`](nsxpcconnectionerrormaximum-swift.var.md) — The upper bounds of XPC connection error code values.
- [`NSXPCConnectionCodeSigningRequirementFailure`](nsxpcconnectioncodesigningrequirementfailure-swift.var.md) — A code-signing requirement check failed.
