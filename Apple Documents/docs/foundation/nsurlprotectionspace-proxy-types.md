---
title: "NSURLProtectionSpace proxy types"
path: /documentation/foundation/nsurlprotectionspace-proxy-types
url: https://developer.apple.com/documentation/foundation/nsurlprotectionspace-proxy-types
kind: collectionGroup
module: Foundation
---

# NSURLProtectionSpace proxy types

*API Collection*

These constants describe the supported proxy types used in [`init(proxyHost:port:type:realm:authenticationMethod:)`](urlprotectionspace/init(proxyhost_port_type_realm_authenticationmethod_)~9ca00e.md) and returned by [`proxyType`](urlprotectionspace/proxytype.md).

## Topics

### Proxy types

- [`NSURLProtectionSpaceHTTPProxy`](nsurlprotectionspacehttpproxy.md) — The proxy type for HTTP proxies.
- [`NSURLProtectionSpaceHTTPSProxy`](nsurlprotectionspacehttpsproxy.md) — The proxy type for HTTPS proxies.
- [`NSURLProtectionSpaceFTPProxy`](nsurlprotectionspaceftpproxy.md) — The proxy type for FTP proxies. *(deprecated)*
- [`NSURLProtectionSpaceSOCKSProxy`](nsurlprotectionspacesocksproxy.md) — The proxy type for SOCKS proxies.

## See Also

### Identifying protection space properties

- [NSURLProtectionSpace protocol types](nsurlprotectionspace-protocol-types.md) — These constants describe the supported protocols for a protection space, as returned by [`protocol`](urlprotectionspace/protocol.md).
- [NSURLProtectionSpace authentication method constants](nsurlprotectionspace-authentication-method-constants.md) — Constants describing known values of the [`authenticationMethod`](urlprotectionspace/authenticationmethod.md) property of a [`URLProtectionSpace`](urlprotectionspace.md).
