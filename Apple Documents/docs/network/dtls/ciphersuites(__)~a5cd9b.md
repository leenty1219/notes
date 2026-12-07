---
title: "cipherSuites(_:)"
path: /documentation/network/dtls/ciphersuites(_:)
url: https://developer.apple.com/documentation/network/dtls/ciphersuites(_:)
kind: method
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# cipherSuites(_:)

*Instance Method*

Set DTLS ciphersuites to the set of enabled ciphersuites.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func cipherSuites(_ suites: [tls_ciphersuite_t]) -> DTLS
```

## Parameters

- `suites`: The cipher suites to set.
