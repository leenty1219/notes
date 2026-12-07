---
title: "CFStreamErrorDomain"
path: /documentation/corefoundation/cfstreamerrordomain
url: https://developer.apple.com/documentation/corefoundation/cfstreamerrordomain
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStreamErrorDomain

*Enumeration*

Defines constants for values returned in the domain field of the `CFStreamError` structure.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFStreamErrorDomain
```

## Overview

These constants indicate how the error code in the `error` field in the [`CFStreamError`](cfstreamerror.md) structure should be interpreted.

## Topics

### Constants

- [`CFStreamErrorDomain.custom`](cfstreamerrordomain/custom.md) — The error code is a custom error code. *(deprecated)*
- [`CFStreamErrorDomain.POSIX`](cfstreamerrordomain/posix.md) — The error code is an error code defined in `errno.h`.
- [`CFStreamErrorDomain.macOSStatus`](cfstreamerrordomain/macosstatus.md) — The error is an OSStatus value defined in `MacErrors.h`.

### Initializers

- [`init(rawValue:)`](cfstreamerrordomain/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`CFStreamStatus`](cfstreamstatus.md) — Constants that describe the status of a stream.
- [CFStream Error Domain Constants (CFHost)](cfstream-error-domain-constants-cfhost.md) — Defines constants for values returned in the domain field of the `CFStreamError` structure.
- [Error Subdomains](error-subdomains.md) — Subdomains used to determine how to interpret an error in the `kCFStreamErrorDomainSOCKS` domain.
- [Secure Sockets (SOCKS) Errors](../cfnetwork/1518266-secure-sockets-socks-errors.md) — Error codes returned by the `kCFStreamErrorDomainSOCKS` error domain.
- [`CFStreamEventType`](cfstreameventtype.md) — Defines constants for stream-related events.
- [Stream Properties](stream-properties.md) — Stream property names that can be set or copied.
- [CFStream Property SSL Settings Constants](cfstream-property-ssl-settings-constants.md) — Constants for use in a `CFDictionary` object that is the value of the `kCFStreamPropertySSLSettings` stream property key.
- [CFStream Socket Security Level Constants](cfstream-socket-security-level-constants.md) — Constants for setting the security level of a socket stream.
- [CFStream SOCKS Proxy Key Constants](cfstream-socks-proxy-key-constants.md) — Constants for SOCKS Proxy `CFDictionary` keys.
- [Stream Service Types](stream-service-types.md) — String constants that specify the service type of a stream.
