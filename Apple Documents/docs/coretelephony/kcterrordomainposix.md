---
title: "kCTErrorDomainPOSIX"
path: /documentation/coretelephony/kcterrordomainposix
url: https://developer.apple.com/documentation/coretelephony/kcterrordomainposix
kind: var
module: Core Telephony
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+"
---

# kCTErrorDomainPOSIX

*Global Variable*

The domain value for errors from POSIX.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+

```swift
var kCTErrorDomainPOSIX: Int { get }
```

## Discussion

POSIX error codes are listed in `sys/errno.h`.

## See Also

### Error Domains

- [`kCTErrorDomainMach`](kcterrordomainmach.md) — The domain value for errors reported by Mach.
- [`kCTErrorDomainNoError`](kcterrordomainnoerror.md) — The domain value indicating there is no error.
