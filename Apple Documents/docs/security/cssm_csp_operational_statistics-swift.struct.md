---
title: "cssm_csp_operational_statistics"
path: /documentation/security/cssm_csp_operational_statistics-swift.struct
url: https://developer.apple.com/documentation/security/cssm_csp_operational_statistics-swift.struct
kind: struct
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# cssm_csp_operational_statistics

*Structure*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct cssm_csp_operational_statistics
```

## Topics

### Initializers

- [`init()`](cssm_csp_operational_statistics-swift.struct/init().md)
- [`init(UserAuthenticated:DeviceFlags:TokenMaxSessionCount:TokenOpenedSessionCount:TokenMaxRWSessionCount:TokenOpenedRWSessionCount:TokenTotalPublicMem:TokenFreePublicMem:TokenTotalPrivateMem:TokenFreePrivateMem:)`](cssm_csp_operational_statistics-swift.struct/init(userauthenticated_deviceflags_tokenmaxsessioncount_tokenopenedsessioncount_tokenmaxrwsessioncount_tokenopenedrwsess~76c602.md)

### Instance Properties

- [`DeviceFlags`](cssm_csp_operational_statistics-swift.struct/deviceflags.md)
- [`TokenFreePrivateMem`](cssm_csp_operational_statistics-swift.struct/tokenfreeprivatemem.md)
- [`TokenFreePublicMem`](cssm_csp_operational_statistics-swift.struct/tokenfreepublicmem.md)
- [`TokenMaxRWSessionCount`](cssm_csp_operational_statistics-swift.struct/tokenmaxrwsessioncount.md)
- [`TokenMaxSessionCount`](cssm_csp_operational_statistics-swift.struct/tokenmaxsessioncount.md)
- [`TokenOpenedRWSessionCount`](cssm_csp_operational_statistics-swift.struct/tokenopenedrwsessioncount.md)
- [`TokenOpenedSessionCount`](cssm_csp_operational_statistics-swift.struct/tokenopenedsessioncount.md)
- [`TokenTotalPrivateMem`](cssm_csp_operational_statistics-swift.struct/tokentotalprivatemem.md)
- [`TokenTotalPublicMem`](cssm_csp_operational_statistics-swift.struct/tokentotalpublicmem.md)
- [`UserAuthenticated`](cssm_csp_operational_statistics-swift.struct/userauthenticated.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
