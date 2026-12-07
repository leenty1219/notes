---
title: "kCFStreamPropertySOCKSProxy"
path: /documentation/corefoundation/kcfstreampropertysocksproxy
url: https://developer.apple.com/documentation/corefoundation/kcfstreampropertysocksproxy
kind: var
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCFStreamPropertySOCKSProxy

*Global Variable*

SOCKS proxy property key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCFStreamPropertySOCKSProxy: CFString
```

## Discussion

To set a `CFStream` object to use a SOCKS proxy, call [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) or [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md) with the property name set to `kCFStreamPropertySOCKSProxy` and its value set to a `CFDictionary` object having at minimum a `kCFStreamPropertySOCKSProxyHost` key and a `kCFStreamPropertySOCKSProxyPort` key. For information on these keys, see [CFStream SOCKS Proxy Key Constants](cfstream-socks-proxy-key-constants.md). SystemConfiguration returns a CFDictionary for SOCKS proxies that is usable without modification.

## See Also

### Constants

- [`appendToFile`](cfstreampropertykey/appendtofile.md) — Value is a `CFBoolean` value that indicates whether to append the written data to a file, if it already exists, rather than to replace its contents.
- [`dataWritten`](cfstreampropertykey/datawritten.md) — Value is a `CFData` object that contains all the bytes written to a writable memory stream. You cannot modify this value.
- [`fileCurrentOffset`](cfstreampropertykey/filecurrentoffset.md) — Value is a `CFNumber` object containing the current file offset.
- [`socketNativeHandle`](cfstreampropertykey/socketnativehandle.md) — Value is a `CFData` object that contains the native handle for a socket stream—of type [`CFSocketNativeHandle`](cfsocketnativehandle.md)—to which the socket stream is connected.
- [`socketRemoteHostName`](cfstreampropertykey/socketremotehostname.md) — Value is a `CFString` object containing the name of the host to which the socket stream is connected or `NULL` if unknown.
- [`socketRemotePortNumber`](cfstreampropertykey/socketremoteportnumber.md) — Value is a `CFNumber` object containing the remote port number to which the socket stream is connected or `NULL` if unknown.
- [`kCFStreamPropertyShouldCloseNativeSocket`](kcfstreampropertyshouldclosenativesocket.md) — Should Close Native Socket property key.
- [`kCFStreamPropertySocketSecurityLevel`](kcfstreampropertysocketsecuritylevel.md) — Socket Security Level property key.
- [`kCFStreamPropertySSLPeerCertificates`](../cfnetwork/kcfstreampropertysslpeercertificates.md) — SSL Peer Certificates property key for copy operations, which return a `CFArray` object containing `SecCertificateRef` objects. *(deprecated)*
- [`kCFStreamPropertySSLPeerTrust`](../cfnetwork/kcfstreampropertysslpeertrust.md) — SSL Peer Trust property key for copy operations, which return a `SecTrustRef` object containing the result of the SSL handshake.
- [`kCFStreamPropertySSLSettings`](../cfnetwork/kcfstreampropertysslsettings.md) — SSL Settings property key for set operations.
- [`kCFStreamPropertySSLContext`](../cfnetwork/kcfstreampropertysslcontext.md)
- [`kCFStreamPropertyProxyLocalBypass`](../cfnetwork/kcfstreampropertyproxylocalbypass.md) — Proxy Local Bypass property key.
- [`kCFStreamPropertySocketRemoteHost`](../cfnetwork/kcfstreampropertysocketremotehost.md) — The key’s value is a `CFHostRef` for the remote host if it is known. If not, its value is `NULL`.
- [`kCFStreamPropertySocketRemoteNetService`](../cfnetwork/kcfstreampropertysocketremotenetservice.md) — The key’s value is a `CFNetServiceRef` for the remote network service if it is known. If not, its value is `NULL`.
