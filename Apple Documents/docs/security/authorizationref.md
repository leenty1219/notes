---
title: "AuthorizationRef"
path: /documentation/security/authorizationref
url: https://developer.apple.com/documentation/security/authorizationref
kind: typealias
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AuthorizationRef

*Type Alias*

A pointer to an opaque authorization reference structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias AuthorizationRef = OpaquePointer
```

## Discussion

This data type points to a structure the Security Server uses to store information about the authorization session. Use the functions described in [Authorization Services](authorization-services.md) to create, access, and free the authorization reference.
