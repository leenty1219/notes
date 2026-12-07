---
title: "nw_error_t"
path: /documentation/network/nw_error_t
url: https://developer.apple.com/documentation/network/nw_error_t
kind: typealias
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_error_t

*Type Alias*

The errors returned by the Network framework.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias nw_error_t = any OS_nw_error
```

## Topics

### Inspecting Errors

- [`nw_error_get_error_domain(_:)`](nw_error_get_error_domain(__)~95200b.md) — Accesses the domain of the network error.
- [`nw_error_domain_t`](nw_error_domain_t.md) — The error domain for errors used by the Network framework.
- [`nw_error_get_error_code(_:)`](nw_error_get_error_code(__)~0891c9.md) — Accesses the specific code of the network error.
- [`nw_error_copy_cf_error(_:)`](nw_error_copy_cf_error(__)~7ae65c.md) — Returns a copy of a network error.
