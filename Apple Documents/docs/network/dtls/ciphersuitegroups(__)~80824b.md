---
title: "cipherSuiteGroups(_:)"
path: /documentation/network/dtls/ciphersuitegroups(_:)
url: https://developer.apple.com/documentation/network/dtls/ciphersuitegroups(_:)
kind: method
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# cipherSuiteGroups(_:)

*Instance Method*

Set DTLS ciphersuite groups to the set of enabled ciphersuites.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func cipherSuiteGroups(_ groups: [tls_ciphersuite_group_t]) -> DTLS
```

## Parameters

- `groups`: The cipher suite groups to set.
