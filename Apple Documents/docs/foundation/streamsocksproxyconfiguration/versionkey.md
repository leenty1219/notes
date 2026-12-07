---
title: "versionKey"
path: /documentation/foundation/streamsocksproxyconfiguration/versionkey
url: https://developer.apple.com/documentation/foundation/streamsocksproxyconfiguration/versionkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# versionKey

*Type Property*

Value is either `NSStreamSOCKSProxyVersion4` or `NSStreamSOCKSProxyVersion5`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let versionKey: StreamSOCKSProxyConfiguration
```

## Discussion

If this key is not present, `NSStreamSOCKSProxyVersion5` is used by default.

## See Also

### Type Properties

- [`hostKey`](hostkey.md) — Value is an `NSString` object that represents the SOCKS proxy host.
- [`passwordKey`](passwordkey.md) — Value is an `NSString` object containing the user’s password.
- [`portKey`](portkey.md) — Value is an `NSNumber` object containing an integer that represents the port on which the proxy listens.
- [`userKey`](userkey.md) — Value is an `NSString` object containing the user’s name.
