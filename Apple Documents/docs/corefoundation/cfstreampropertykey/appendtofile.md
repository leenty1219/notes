---
title: "appendToFile"
path: /documentation/corefoundation/cfstreampropertykey/appendtofile
url: https://developer.apple.com/documentation/corefoundation/cfstreampropertykey/appendtofile
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# appendToFile

*Type Property*

Value is a `CFBoolean` value that indicates whether to append the written data to a file, if it already exists, rather than to replace its contents.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let appendToFile: CFStreamPropertyKey!
```

## Discussion

You must set this value before opening the writable file stream. The default value is `kCFBooleanFalse`, indicating that the stream should replace any pre-existing file. You cannot read this value.

## See Also

### Constants

- [`dataWritten`](datawritten.md) — Value is a `CFData` object that contains all the bytes written to a writable memory stream. You cannot modify this value.
- [`fileCurrentOffset`](filecurrentoffset.md) — Value is a `CFNumber` object containing the current file offset.
- [`socketNativeHandle`](socketnativehandle.md) — Value is a `CFData` object that contains the native handle for a socket stream—of type [`CFSocketNativeHandle`](../cfsocketnativehandle.md)—to which the socket stream is connected.
- [`socketRemoteHostName`](socketremotehostname.md) — Value is a `CFString` object containing the name of the host to which the socket stream is connected or `NULL` if unknown.
- [`socketRemotePortNumber`](socketremoteportnumber.md) — Value is a `CFNumber` object containing the remote port number to which the socket stream is connected or `NULL` if unknown.
- [`kCFStreamPropertyShouldCloseNativeSocket`](../kcfstreampropertyshouldclosenativesocket.md) — Should Close Native Socket property key.
- [`kCFStreamPropertySocketSecurityLevel`](../kcfstreampropertysocketsecuritylevel.md) — Socket Security Level property key.
- [`kCFStreamPropertySSLPeerCertificates`](../../cfnetwork/kcfstreampropertysslpeercertificates.md) — SSL Peer Certificates property key for copy operations, which return a `CFArray` object containing `SecCertificateRef` objects. *(deprecated)*
- [`kCFStreamPropertySSLPeerTrust`](../../cfnetwork/kcfstreampropertysslpeertrust.md) — SSL Peer Trust property key for copy operations, which return a `SecTrustRef` object containing the result of the SSL handshake.
- [`kCFStreamPropertySSLSettings`](../../cfnetwork/kcfstreampropertysslsettings.md) — SSL Settings property key for set operations.
- [`kCFStreamPropertySSLContext`](../../cfnetwork/kcfstreampropertysslcontext.md)
- [`kCFStreamPropertySOCKSProxy`](../kcfstreampropertysocksproxy.md) — SOCKS proxy property key.
- [`kCFStreamPropertyProxyLocalBypass`](../../cfnetwork/kcfstreampropertyproxylocalbypass.md) — Proxy Local Bypass property key.
- [`kCFStreamPropertySocketRemoteHost`](../../cfnetwork/kcfstreampropertysocketremotehost.md) — The key’s value is a `CFHostRef` for the remote host if it is known. If not, its value is `NULL`.
- [`kCFStreamPropertySocketRemoteNetService`](../../cfnetwork/kcfstreampropertysocketremotenetservice.md) — The key’s value is a `CFNetServiceRef` for the remote network service if it is known. If not, its value is `NULL`.
