---
title: "kCFStreamPropertyShouldCloseNativeSocket"
path: /documentation/corefoundation/kcfstreampropertyshouldclosenativesocket
url: https://developer.apple.com/documentation/corefoundation/kcfstreampropertyshouldclosenativesocket
kind: var
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCFStreamPropertyShouldCloseNativeSocket

*Global Variable*

Should Close Native Socket property key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCFStreamPropertyShouldCloseNativeSocket: CFString
```

## Discussion

If set to `kCFBooleanTrue`, the stream will close and release the underlying native socket when the stream is released. If set to `kCFBooleanFalse`, the stream will not close and release the underlying native socket when the stream is released. If a stream is created with a native socket, the default value of this property is `kCFBooleanFalse`. This property is only available for socket streams. It can be set by calling [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) and [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md), and it can be copied by [`CFReadStreamCopyProperty(_:_:)`](cfreadstreamcopyproperty(____)~1bc479.md) and [`CFWriteStreamCopyProperty(_:_:)`](cfwritestreamcopyproperty(____)~6f234c.md).

## See Also

### Constants

- [`appendToFile`](cfstreampropertykey/appendtofile.md) — Value is a `CFBoolean` value that indicates whether to append the written data to a file, if it already exists, rather than to replace its contents.
- [`dataWritten`](cfstreampropertykey/datawritten.md) — Value is a `CFData` object that contains all the bytes written to a writable memory stream. You cannot modify this value.
- [`fileCurrentOffset`](cfstreampropertykey/filecurrentoffset.md) — Value is a `CFNumber` object containing the current file offset.
- [`socketNativeHandle`](cfstreampropertykey/socketnativehandle.md) — Value is a `CFData` object that contains the native handle for a socket stream—of type [`CFSocketNativeHandle`](cfsocketnativehandle.md)—to which the socket stream is connected.
- [`socketRemoteHostName`](cfstreampropertykey/socketremotehostname.md) — Value is a `CFString` object containing the name of the host to which the socket stream is connected or `NULL` if unknown.
- [`socketRemotePortNumber`](cfstreampropertykey/socketremoteportnumber.md) — Value is a `CFNumber` object containing the remote port number to which the socket stream is connected or `NULL` if unknown.
- [`kCFStreamPropertySocketSecurityLevel`](kcfstreampropertysocketsecuritylevel.md) — Socket Security Level property key.
- [`kCFStreamPropertySSLPeerCertificates`](../cfnetwork/kcfstreampropertysslpeercertificates.md) — SSL Peer Certificates property key for copy operations, which return a `CFArray` object containing `SecCertificateRef` objects. *(deprecated)*
- [`kCFStreamPropertySSLPeerTrust`](../cfnetwork/kcfstreampropertysslpeertrust.md) — SSL Peer Trust property key for copy operations, which return a `SecTrustRef` object containing the result of the SSL handshake.
- [`kCFStreamPropertySSLSettings`](../cfnetwork/kcfstreampropertysslsettings.md) — SSL Settings property key for set operations.
- [`kCFStreamPropertySSLContext`](../cfnetwork/kcfstreampropertysslcontext.md)
- [`kCFStreamPropertySOCKSProxy`](kcfstreampropertysocksproxy.md) — SOCKS proxy property key.
- [`kCFStreamPropertyProxyLocalBypass`](../cfnetwork/kcfstreampropertyproxylocalbypass.md) — Proxy Local Bypass property key.
- [`kCFStreamPropertySocketRemoteHost`](../cfnetwork/kcfstreampropertysocketremotehost.md) — The key’s value is a `CFHostRef` for the remote host if it is known. If not, its value is `NULL`.
- [`kCFStreamPropertySocketRemoteNetService`](../cfnetwork/kcfstreampropertysocketremotenetservice.md) — The key’s value is a `CFNetServiceRef` for the remote network service if it is known. If not, its value is `NULL`.
