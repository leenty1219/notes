---
title: "errSSLATSMinimumKeySizeViolation"
path: /documentation/security/errsslatsminimumkeysizeviolation
url: https://developer.apple.com/documentation/security/errsslatsminimumkeysizeviolation
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# errSSLATSMinimumKeySizeViolation

*Global Variable*

The peer key size isn’t App Transport Security compliant.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var errSSLATSMinimumKeySizeViolation: OSStatus { get }
```

## Discussion

For more information about App Transport Security (ATS) compliance, see [Preventing Insecure Network Connections](preventing-insecure-network-connections.md).
