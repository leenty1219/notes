---
title: "AuthorizationExternalForm"
path: /documentation/security/authorizationexternalform
url: https://developer.apple.com/documentation/security/authorizationexternalform
kind: struct
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationExternalForm

*Structure*

The external representation of an authorization reference.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct AuthorizationExternalForm
```

## Overview

Authorization references are bound by session, process, and time limits, so you can’t store the authorization references for another process to use. Use the functions [`AuthorizationMakeExternalForm(_:_:)`](authorizationmakeexternalform(____)~9a5637.md) and [`AuthorizationCreateFromExternalForm(_:_:)`](authorizationcreatefromexternalform(____)~5861be.md) to externalize and internalize the authorization reference. Apps should take care not to disclose the external authorization reference to potential attackers since any process can use this external authorization reference to access the authorization reference.

## Topics

### Initializers

- [`init()`](authorizationexternalform/init().md)
- [`init(bytes:)`](authorizationexternalform/init(bytes_)~465d3d.md)

### Instance Properties

- [`bytes`](authorizationexternalform/bytes.md) — An array of characters representing the external form of an authorization reference.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
