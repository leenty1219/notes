---
title: "CFStream Socket Security Level Constants"
path: /documentation/corefoundation/cfstream-socket-security-level-constants
url: https://developer.apple.com/documentation/corefoundation/cfstream-socket-security-level-constants
kind: collectionGroup
module: Core Foundation
---

# CFStream Socket Security Level Constants

*API Collection*

Constants for setting the security level of a socket stream.

## Overview

This enumeration defines the preferred constants for setting the security protocol for a socket stream pair when calling [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) or [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md).

## Topics

### Constants

- [`kCFStreamSocketSecurityLevelNone`](kcfstreamsocketsecuritylevelnone.md) — Specifies that no security level be set.
- [`kCFStreamSocketSecurityLevelSSLv2`](kcfstreamsocketsecuritylevelsslv2.md) — Specifies that SSL version 2 be set as the security protocol for a socket stream. *(deprecated)*
- [`kCFStreamSocketSecurityLevelSSLv3`](kcfstreamsocketsecuritylevelsslv3.md) — Specifies that SSL version 3 be set as the security protocol for a socket stream pair. *(deprecated)*
- [`kCFStreamSocketSecurityLevelTLSv1`](kcfstreamsocketsecurityleveltlsv1.md) — Specifies that TLS version 1 be set as the security protocol for a socket stream.
- [`kCFStreamSocketSecurityLevelNegotiatedSSL`](kcfstreamsocketsecuritylevelnegotiatedssl.md) — Specifies that the highest level security protocol that can be negotiated be set as the security protocol for a socket stream.

## See Also

### Setting the Security Protocol

- [`CFReadStreamSetProperty(_:_:_:)`](cfreadstreamsetproperty(______)~eb1035.md) — Sets the value of a property for a stream.
- [`CFWriteStreamSetProperty(_:_:_:)`](cfwritestreamsetproperty(______)~23feb8.md) — Sets the value of a property for a stream.
