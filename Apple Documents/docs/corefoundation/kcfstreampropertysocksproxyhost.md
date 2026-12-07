---
title: "kCFStreamPropertySOCKSProxyHost"
path: /documentation/corefoundation/kcfstreampropertysocksproxyhost
url: https://developer.apple.com/documentation/corefoundation/kcfstreampropertysocksproxyhost
kind: var
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCFStreamPropertySOCKSProxyHost

*Global Variable*

Constant for the SOCKS proxy host key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCFStreamPropertySOCKSProxyHost: CFString
```

## Discussion

This key contains a CFString object that represents the SOCKS proxy host. Defined to match `kSCPropNetProxiesSOCKSProxy`.

## See Also

### Constants

- [`kCFStreamPropertySOCKSProxyPort`](kcfstreampropertysocksproxyport.md) — Constant for the SOCKS proxy host port key.
- [`kCFStreamPropertySOCKSVersion`](kcfstreampropertysocksversion.md) — Constant for the SOCKS version key.
- [`kCFStreamSocketSOCKSVersion4`](kcfstreamsocketsocksversion4.md) — Constant used in the `kCFStreamSockerSOCKSVersion` key to specify SOCKS4 as the SOCKS version for the stream.
- [`kCFStreamSocketSOCKSVersion5`](kcfstreamsocketsocksversion5.md) — Constant used in the `kCFStreamSOCKSVersion` key to specify SOCKS5 as the SOCKS version for the stream.
- [`kCFStreamPropertySOCKSUser`](kcfstreampropertysocksuser.md) — Constant for the key required to set a user name.
- [`kCFStreamPropertySOCKSPassword`](kcfstreampropertysockspassword.md) — Constant for the key required to set a user’s password.
