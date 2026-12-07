---
title: "kCFStreamErrorDomainSOCKS"
path: /documentation/corefoundation/kcfstreamerrordomainsocks
url: https://developer.apple.com/documentation/corefoundation/kcfstreamerrordomainsocks
kind: var
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCFStreamErrorDomainSOCKS

*Global Variable*

The error code is a SOCKS proxy error.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCFStreamErrorDomainSOCKS: Int32
```

## See Also

### Constants

- [`kCFStreamErrorDomainNetDB`](../cfnetwork/kcfstreamerrordomainnetdb.md) — The error code is an error code defined in `netdb.h`.
- [`kCFStreamErrorDomainNetServices`](../cfnetwork/kcfstreamerrordomainnetservices.md) — The error code is a `CFNetService` error code. For details, see the [`CFNetServicesError`](../cfnetwork/cfnetserviceserror.md) enumeration.
- [`kCFStreamErrorDomainMach`](../cfnetwork/kcfstreamerrordomainmach.md) — The error code is a Mach error code defined in `mach/error.h`.
- [`kCFStreamErrorDomainFTP`](../cfnetwork/kcfstreamerrordomainftp.md) — The error code is an FTP error code.
- [`kCFStreamErrorDomainHTTP`](../cfnetwork/kcfstreamerrordomainhttp.md) — The error code is an HTTP error code.
- [`kCFStreamErrorDomainSystemConfiguration`](../cfnetwork/kcfstreamerrordomainsystemconfiguration.md) — The error code is a system configuration error code as defined in `System/ConfigurationSystemConfiguration.h`.
- [`kCFStreamErrorDomainWinSock`](../cfnetwork/kcfstreamerrordomainwinsock.md) — When running CFNetwork code on Windows, this domain returns error codes associated with the underlying TCP/IP stack. You should also note that non-networking errors such as `ENOMEM` are delivered through the POSIX domain. See the header ...
- [`kCFStreamErrorDomainSSL`](kcfstreamerrordomainssl.md) — The error code is an SSL error code as defined in `Security/SecureTransport.h`.
