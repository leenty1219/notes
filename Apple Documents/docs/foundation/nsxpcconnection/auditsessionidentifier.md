---
title: "auditSessionIdentifier"
path: /documentation/foundation/nsxpcconnection/auditsessionidentifier
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/auditsessionidentifier
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# auditSessionIdentifier

*Instance Property*

The BSM audit session identifier for the connecting process.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var auditSessionIdentifier: au_asid_t { get }
```

## Discussion

This attribute may be used by the listener delegate to accept or reject connections.

## See Also

### Working with security attributes

- [`processIdentifier`](processidentifier.md) — The process ID (PID) of the connecting process.
- [`effectiveGroupIdentifier`](effectivegroupidentifier.md) — The effective group ID (EGID) of the connecting process.
- [`effectiveUserIdentifier`](effectiveuseridentifier.md) — The effective user ID (EUID) of the connecting process.
