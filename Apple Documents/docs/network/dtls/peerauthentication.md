---
title: "DTLS.PeerAuthentication"
path: /documentation/network/dtls/peerauthentication
url: https://developer.apple.com/documentation/network/dtls/peerauthentication
kind: enum
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# DTLS.PeerAuthentication

*Enumeration*

PeerAuthentication specifies how to authenticate the peer end of the connection.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum PeerAuthentication
```

## Overview

For clients, the default is `none`. For servers, the default is `required`.

## Topics

### Enumeration Cases

- [`DTLS.PeerAuthentication.none`](peerauthentication/none.md) — Do not authenticate the peer.
- [`DTLS.PeerAuthentication.optional`](peerauthentication/optional.md) — Requests the peer certificate, but if none is provided, proceed with the connection.
- [`DTLS.PeerAuthentication.required`](peerauthentication/required.md) — Always authenticate the peer.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
