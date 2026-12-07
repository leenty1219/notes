---
title: "NSXPCConnectionCodeSigningRequirementFailure"
path: /documentation/foundation/nsxpcconnectioncodesigningrequirementfailure-c.enum.case
url: https://developer.apple.com/documentation/foundation/nsxpcconnectioncodesigningrequirementfailure-c.enum.case
kind: case
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# NSXPCConnectionCodeSigningRequirementFailure

*Enumeration Case*

A code-signing requirement check failed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
NSXPCConnectionCodeSigningRequirementFailure
```

## Discussion

This error represents a failure to meet the requirement set by a call to [`NSXPCConnection`](nsxpcconnection.md)‘s [`setCodeSigningRequirement(_:)`](nsxpcconnection/setcodesigningrequirement(__)~7f6b3f.md) method, or NSXPCConnectionListener’s [`setConnectionCodeSigningRequirement(_:)`](nsxpclistener/setconnectioncodesigningrequirement(__)~ad0775.md) method.

## See Also

### Error codes

- [`NSXPCConnectionInterrupted`](nsxpcconnectioninterrupted-c.enum.case.md) — The XPC connection was interrupted.
- [`NSXPCConnectionInvalid`](nsxpcconnectioninvalid-c.enum.case.md) — The XPC connection was invalid.
- [`NSXPCConnectionReplyInvalid`](nsxpcconnectionreplyinvalid-c.enum.case.md) — The XPC connection reply was invalid.
- [`NSXPCConnectionErrorMinimum`](nsxpcconnectionerrorminimum-c.enum.case.md) — The lower bounds of XPC connection error code values.
- [`NSXPCConnectionErrorMaximum`](nsxpcconnectionerrormaximum-c.enum.case.md) — The upper bounds of XPC connection error code values.
