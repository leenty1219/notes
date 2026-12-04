---
title: "hostName"
path: /documentation/foundation/netservice/hostname
url: https://developer.apple.com/documentation/foundation/netservice/hostname
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# hostName

*Instance Property*

A string containing the DNS hostname for this service.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var hostName: String? { get }
```

## Discussion

This value is `nil` until the service has been resolved (when `addresses` is non-`nil`).
