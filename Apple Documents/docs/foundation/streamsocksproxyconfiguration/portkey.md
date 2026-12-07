---
title: "portKey"
path: /documentation/foundation/streamsocksproxyconfiguration/portkey
url: https://developer.apple.com/documentation/foundation/streamsocksproxyconfiguration/portkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# portKey

*Type Property*

Value is an `NSNumber` object containing an integer that represents the port on which the proxy listens.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let portKey: StreamSOCKSProxyConfiguration
```

## See Also

### Type Properties

- [`hostKey`](hostkey.md) — Value is an `NSString` object that represents the SOCKS proxy host.
- [`passwordKey`](passwordkey.md) — Value is an `NSString` object containing the user’s password.
- [`userKey`](userkey.md) — Value is an `NSString` object containing the user’s name.
- [`versionKey`](versionkey.md) — Value is either `NSStreamSOCKSProxyVersion4` or `NSStreamSOCKSProxyVersion5`.
